use cpal::{
    Sample, SampleFormat,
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
    peak: AtomicU32,
}

impl Meter {
    fn observe<T: Sample>(&self, data: &[T])
    where
        f32: cpal::FromSample<T>,
    {
        let peak = data
            .iter()
            .map(|s| s.to_sample::<f32>().abs())
            .fold(0.0, f32::max);
        self.peak
            .fetch_max((peak.min(1.0) * 100.0).round() as u32, Relaxed);
        if !data.is_empty() {
            self.received.store(true, Relaxed);
        }
    }

    fn result(&self, end: End, elapsed: Duration) -> Result<Option<(u64, u32)>, String> {
        match end {
            End::Cancel => Ok(None),
            End::DeviceError => Err("Microphone disconnected or input stream failed.".into()),
            End::Stop => {
                if !self.received.load(Relaxed) {
                    return Err("No audio received. Check the input device and try again.".into());
                }
                Ok(Some((elapsed.as_millis() as u64, self.peak.load(Relaxed))))
            }
        }
    }
}

fn capture(
    end: mpsc::Receiver<End>,
    errors: mpsc::SyncSender<End>,
    ready: Channel<()>,
) -> Result<Option<(u64, u32)>, String> {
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
    ready
        .send(())
        .map_err(|_| "The microphone check window closed.")?;
    let reason = end
        .recv_timeout(LIMIT.saturating_sub(started.elapsed()))
        .unwrap_or(End::Stop);
    let elapsed = started.elapsed();
    drop(stream);
    meter.result(reason, elapsed)
}

#[tauri::command]
pub async fn start_check(
    window: WebviewWindow,
    ready: Channel<()>,
) -> Result<Option<(u64, u32)>, String> {
    if window.label() != "main" {
        return Err("Unauthorized window.".into());
    }
    let check = window.state::<Check>();
    let (errors, end) = check.begin()?;
    let result = if window.is_focused().unwrap_or(false) && window.is_visible().unwrap_or(false) {
        tauri::async_runtime::spawn_blocking(move || capture(end, errors, ready))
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
        assert_eq!(
            meter.result(End::Stop, Duration::from_millis(750)),
            Ok(Some((750, 50)))
        );
    }

    #[test]
    fn silence_is_distinct_from_no_input() {
        let meter = Meter::default();
        assert!(meter.result(End::Stop, Duration::from_millis(10)).is_err());
        meter.observe(&[32768u16; 160]);
        assert_eq!(
            meter.result(End::Stop, Duration::from_millis(10)),
            Ok(Some((10, 0)))
        );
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
