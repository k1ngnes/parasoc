use cpal::{
    SampleFormat,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        mpsc,
    },
    time::{Duration, Instant},
};
use tauri::{Manager, WebviewWindow, ipc::Channel};

const UPDATE: Duration = Duration::from_millis(50);
// Silence is null across IPC. JSON cannot represent negative infinity.
type Dbfs = Option<f32>;
type CheckResult = Result<Option<(u64, Dbfs)>, String>;

fn dbfs(bits: u32) -> Dbfs {
    let amplitude = f32::from_bits(bits);
    (amplitude > 0.0).then(|| 20.0 * amplitude.log10())
}

const LIMIT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy)]
enum End {
    Stop,
    Cancel,
    DeviceError,
}

#[derive(Default)]
pub struct Check(Mutex<Option<mpsc::SyncSender<End>>>);

impl Check {
    fn begin(&self) -> Result<(mpsc::SyncSender<End>, mpsc::Receiver<End>), String> {
        let mut active = self.0.lock().unwrap();
        if active.is_some() {
            return Err("A microphone check is already running.".into());
        }
        let (send, receive) = mpsc::sync_channel(1);
        *active = Some(send.clone());
        Ok((send, receive))
    }

    fn finish(&self, end: End) {
        if let Some(send) = self.0.lock().unwrap().as_ref() {
            let _ = send.try_send(end);
        }
    }

    pub fn cancel(&self) {
        self.finish(End::Cancel);
    }
}

#[derive(Default)]
struct Meter {
    received: AtomicBool,
    interval: AtomicU32,
    peak: AtomicU32,
}

impl Meter {
    fn observe<T: cpal::SizedSample>(&self, data: &[T])
    where
        f32: cpal::FromSample<T>,
    {
        let peak = data
            .iter()
            .map(|sample| {
                let value = sample.to_sample::<f32>();
                // The positive endpoint of 16-bit PCM converts just below +1.
                if T::FORMAT != SampleFormat::F32 && value == 32767.0 / 32768.0 {
                    1.0
                } else {
                    value.abs()
                }
            })
            .fold(0.0, f32::max);
        // Nonnegative float bits sort in amplitude order.
        let bits = peak.min(1.0).to_bits();
        self.peak.fetch_max(bits, Relaxed);
        self.interval.fetch_max(bits, Relaxed);
        if !data.is_empty() {
            self.received.store(true, Relaxed);
        }
    }

    fn levels(&self) -> (Dbfs, Dbfs) {
        (
            dbfs(self.interval.swap(0, Relaxed)),
            dbfs(self.peak.load(Relaxed)),
        )
    }

    fn result(&self, end: End, elapsed: Duration) -> CheckResult {
        match end {
            End::Cancel => Ok(None),
            End::DeviceError => Err("Microphone disconnected or input stream failed.".into()),
            End::Stop => {
                if !self.received.load(Relaxed) {
                    return Err("No audio received. Check the input device and try again.".into());
                }
                Ok(Some((
                    elapsed.as_millis() as u64,
                    dbfs(self.peak.load(Relaxed)),
                )))
            }
        }
    }
}

fn capture(
    end: mpsc::Receiver<End>,
    errors: mpsc::SyncSender<End>,
    levels: Channel<(Dbfs, Dbfs)>,
) -> CheckResult {
    let device = cpal::default_host()
        .default_input_device()
        .ok_or("No default microphone found.")?;
    let config = device
        .default_input_config()
        .map_err(|_| "Cannot read the default microphone configuration.")?;
    let format = config.sample_format();
    if !matches!(
        format,
        SampleFormat::F32 | SampleFormat::I16 | SampleFormat::U16
    ) {
        return Err(format!("Unsupported microphone format: {format}."));
    }
    let meter = Arc::new(Meter::default());
    let input = meter.clone();
    if end.try_recv().is_ok() {
        return Ok(None);
    }
    let stream = device
        .build_input_stream_raw(
            &config.config(),
            format,
            move |data, _| {
                // Only aggregate signal statistics leave the audio callback.
                match format {
                    SampleFormat::F32 => input.observe(data.as_slice::<f32>().unwrap()),
                    SampleFormat::I16 => input.observe(data.as_slice::<i16>().unwrap()),
                    SampleFormat::U16 => input.observe(data.as_slice::<u16>().unwrap()),
                    _ => unreachable!(),
                }
            },
            move |_| {
                let _ = errors.try_send(End::DeviceError);
            },
            None,
        )
        .map_err(|_| "Cannot open the microphone. Check access and the default input.")?;
    if let Ok(reason) = end.try_recv() {
        return meter.result(reason, Duration::ZERO);
    }
    stream.play().map_err(|_| "Cannot start the microphone.")?;
    let started = Instant::now();
    let reason = loop {
        levels
            .send(meter.levels())
            .map_err(|_| "The microphone check window closed.")?;
        let remaining = LIMIT.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            break End::Stop;
        }
        match end.recv_timeout(remaining.min(UPDATE)) {
            Ok(reason) => break reason,
            Err(mpsc::RecvTimeoutError::Disconnected) => break End::Cancel,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
        }
    };
    let elapsed = started.elapsed();
    drop(stream);
    meter.result(reason, elapsed)
}

#[tauri::command]
pub async fn start_check(window: WebviewWindow, levels: Channel<(Dbfs, Dbfs)>) -> CheckResult {
    if window.label() != "main" {
        return Err("Unauthorized window.".into());
    }
    let check = window.state::<Check>();
    let (errors, end) = check.begin()?;
    let result = if window.is_focused().unwrap_or(false) && window.is_visible().unwrap_or(false) {
        tauri::async_runtime::spawn_blocking(move || capture(end, errors, levels))
            .await
            .map_err(|_| "Microphone worker failed.".to_string())
            .and_then(|r| r)
    } else {
        Err("Focus the Parasoc window to check the microphone.".into())
    };
    check.0.lock().unwrap().take();
    result
}

#[tauri::command]
pub fn end_check(window: WebviewWindow, cancel: bool) -> Result<(), String> {
    if window.label() != "main" {
        return Err("Unauthorized window.".into());
    }
    window
        .state::<Check>()
        .finish(if cancel { End::Cancel } else { End::Stop });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_time_is_independent_of_sample_count() {
        let meter = Meter::default();
        meter.observe(&[-16384i16, 0, 0, 0]);
        meter.observe(&[8192i16; 4]);
        let (ms, peak) = meter
            .result(End::Stop, Duration::from_millis(750))
            .unwrap()
            .unwrap();
        assert_eq!(ms, 750);
        assert!((peak.unwrap() + 6.0206).abs() < 0.001);
    }

    #[test]
    fn silence_is_distinct_from_no_input() {
        let meter = Meter::default();
        assert!(meter.result(End::Stop, Duration::from_millis(10)).is_err());
        meter.observe(&[32768u16; 160]);
        assert_eq!(
            meter.result(End::Stop, Duration::from_millis(10)),
            Ok(Some((10, None)))
        );
    }

    #[test]
    fn live_peak_resets_but_session_peak_survives_quiet_input() {
        let meter = Meter::default();
        meter.observe(&[0.15f32, -0.25]);
        let (live, peak) = meter.levels();
        assert!((live.unwrap() + 12.0412).abs() < 0.001);
        assert_eq!(live, peak);
        meter.observe(&[0.001f32]);
        let (quiet, held) = meter.levels();
        assert!((quiet.unwrap() + 60.0).abs() < 0.001);
        assert_eq!(held, peak);
        assert_eq!(meter.levels(), (None, peak));
    }

    #[test]
    fn clipping_is_held_even_if_the_final_interval_is_silent() {
        let meter = Meter::default();
        meter.observe(&[0.999f32]);
        assert!(meter.levels().0.unwrap() < 0.0);
        meter.observe(&[1.2f32]);
        assert_eq!(meter.levels(), (Some(0.0), Some(0.0)));
        assert_eq!(
            meter.result(End::Stop, Duration::ZERO),
            Ok(Some((0, Some(0.0))))
        );
        let near_limit = Meter::default();
        near_limit.observe(&[i16::MIN + 1, i16::MAX - 1]);
        assert!(near_limit.levels().0.unwrap() < 0.0);
        for sample in [i16::MIN, i16::MAX] {
            let input = Meter::default();
            input.observe(&[sample]);
            assert_eq!(input.levels().0, Some(0.0));
        }
    }

    #[test]
    fn cancellation_and_device_failure_never_return_a_recording() {
        let meter = Meter::default();
        meter.observe(&[0.75f32; 160]);
        assert_eq!(
            meter.result(End::Cancel, Duration::from_millis(10)),
            Ok(None)
        );
        assert!(
            meter
                .result(End::DeviceError, Duration::from_millis(10))
                .is_err()
        );
    }

    #[test]
    fn duplicate_start_is_rejected_and_first_end_wins() {
        let check = Check::default();
        let (_, end) = check.begin().unwrap();
        assert!(check.begin().is_err());
        check.cancel();
        check.finish(End::Stop);
        assert!(matches!(end.try_recv(), Ok(End::Cancel)));
    }
}
