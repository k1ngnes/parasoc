use std::{io::Cursor, path::Path, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    process::Command,
    sync::watch,
};

pub struct Clip {
    pub rate: u32,
    pub samples: Vec<i16>,
}

pub trait SpeechProvider {
    async fn transcribe(
        &self,
        clip: Clip,
        cancelled: watch::Receiver<bool>,
    ) -> Result<Option<String>, String>;
}

pub struct Local {
    language: &'static str,
}

impl Local {
    pub fn new(language: &str) -> Result<Self, String> {
        match language {
            "en" => Ok(Self { language: "en" }),
            "ru" => Ok(Self { language: "ru" }),
            _ => Err("Choose English or Russian for transcription.".into()),
        }
    }
}

fn encode(clip: Clip) -> Result<Vec<u8>, hound::Error> {
    let mut wav = Cursor::new(Vec::with_capacity(44 + clip.samples.len() * 2));
    let mut writer = hound::WavWriter::new(
        &mut wav,
        hound::WavSpec {
            channels: 1,
            sample_rate: clip.rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )?;
    for sample in clip.samples {
        writer.write_sample(sample)?;
    }
    writer.finalize()?;
    Ok(wav.into_inner())
}

fn parse(output: &[u8]) -> Result<String, String> {
    let reply: serde_json::Value =
        serde_json::from_slice(output).map_err(|_| "Invalid speech worker response.")?;
    match reply["error"].as_str() {
        Some("missing_model") => {
            Err("Speech model missing. Run prepare_model.py in services/speech.".into())
        }
        Some("invalid_audio") => Err("The captured audio format is unsupported.".into()),
        Some(_) => Err("Local transcription failed. Try again.".into()),
        None => reply["text"]
            .as_str()
            .map(|text| text.trim().to_owned())
            .ok_or_else(|| "Missing speech worker result.".into()),
    }
}

impl SpeechProvider for Local {
    async fn transcribe(
        &self,
        clip: Clip,
        cancelled: watch::Receiver<bool>,
    ) -> Result<Option<String>, String> {
        // Development checkout only. Never accept executable paths from the UI.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../services/speech");
        run_worker(&root, self.language, clip, cancelled).await
    }
}

async fn run_worker(
    root: &Path,
    language: &str,
    clip: Clip,
    mut cancelled: watch::Receiver<bool>,
) -> Result<Option<String>, String> {
    if *cancelled.borrow() {
        return Ok(None);
    }
    let python = if cfg!(windows) {
        ".venv/Scripts/python.exe"
    } else {
        ".venv/bin/python"
    };
    let wav = encode(clip).map_err(|_| "Could not encode the recorded audio.")?;
    let mut child = Command::new(root.join(python))
        .args(["-B", "-s"])
        .arg(root.join("worker.py"))
        .arg(language)
        .env("HF_HUB_OFFLINE", "1")
        .env_remove("PYTHONPATH")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| "Cannot start local speech. Run uv sync --locked in services/speech.")?;
    let result = tokio::select! {
        biased;
        _ = cancelled.wait_for(|cancel| *cancel) => Ok(None),
        _ = tokio::time::sleep(Duration::from_secs(30)) => Err("Local transcription timed out.".into()),
        reply = exchange(&mut child, wav) => reply.map(Some),
    };
    // Explicitly reap on cancellation, timeout or pipe failure.
    if child.id().is_some() {
        let _ = child.start_kill();
        child
            .wait()
            .await
            .map_err(|_| "Failed to clean up speech worker.")?;
    }
    result
}

async fn exchange(child: &mut tokio::process::Child, wav: Vec<u8>) -> Result<String, String> {
    let mut input = child.stdin.take().ok_or("Missing speech input pipe.")?;
    input
        .write_all(&wav)
        .await
        .map_err(|_| "Speech worker stopped before reading audio.")?;
    drop(input);
    drop(wav);
    let mut output = Vec::new();
    child
        .stdout
        .take()
        .ok_or("Missing speech output pipe.")?
        .take(16385)
        .read_to_end(&mut output)
        .await
        .map_err(|_| "Could not read speech result.")?;
    if output.len() > 16384 {
        return Err("Speech worker response too large.".into());
    }
    if !child.wait().await.is_ok_and(|status| status.success()) {
        return Err("Speech worker failed. Check the local Python installation.".into());
    }
    parse(&output)
}

pub async fn recognize(
    provider: &impl SpeechProvider,
    clip: Clip,
    cancelled: watch::Receiver<bool>,
) -> Result<Option<String>, String> {
    let result = provider.transcribe(clip, cancelled.clone()).await;
    if *cancelled.borrow() {
        Ok(None)
    } else {
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn silence() -> Clip {
        Clip {
            rate: 48000,
            samples: vec![0; 48000],
        }
    }

    #[test]
    fn only_supported_languages_reach_the_worker() {
        for code in ["en", "ru"] {
            assert_eq!(Local::new(code).unwrap().language, code);
        }
        for code in ["", "auto", "zh", "--help"] {
            assert!(Local::new(code).is_err());
        }
    }

    #[test]
    fn wav_preserves_rate_and_signed_samples() {
        let samples = vec![i16::MIN, 0, i16::MAX];
        let bytes = encode(Clip {
            rate: 44100,
            samples: samples.clone(),
        })
        .unwrap();
        let mut reader = hound::WavReader::new(Cursor::new(bytes)).unwrap();
        assert_eq!(reader.spec().channels, 1);
        assert_eq!(reader.spec().sample_rate, 44100);
        assert_eq!(
            reader
                .samples::<i16>()
                .collect::<Result<Vec<_>, _>>()
                .unwrap(),
            samples
        );
    }

    #[test]
    fn malformed_or_failed_response_is_not_a_transcript() {
        for message in ["", "{}", r#"{"text":123}"#, r#"{"error":"missing_model"}"#] {
            assert!(parse(message.as_bytes()).is_err());
        }
    }

    #[tokio::test]
    async fn missing_worker_reports_setup_instructions() {
        let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("missing-service");
        let (_send, cancel) = watch::channel(false);
        let error = run_worker(&missing, "en", silence(), cancel)
            .await
            .unwrap_err();
        assert!(error.contains("uv sync"));
    }

    #[tokio::test]
    async fn cancellation_wins_over_a_ready_result() {
        struct Ready;
        impl SpeechProvider for Ready {
            async fn transcribe(
                &self,
                _: Clip,
                _: watch::Receiver<bool>,
            ) -> Result<Option<String>, String> {
                Ok(Some("late".into()))
            }
        }
        let (_send, cancel) = watch::channel(true);
        assert_eq!(recognize(&Ready, silence(), cancel).await, Ok(None));
    }

    #[tokio::test]
    #[ignore = "requires prepared Python environment, model and Arch ALSA fixture"]
    async fn offline_worker_round_trip() {
        let mut reader = hound::WavReader::open("/usr/share/sounds/alsa/Front_Center.wav").unwrap();
        let clip = Clip {
            rate: reader.spec().sample_rate,
            samples: reader.samples().collect::<Result<_, _>>().unwrap(),
        };
        let (_send, cancel) = watch::channel(false);
        let text = recognize(&Local::new("en").unwrap(), clip, cancel.clone())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(text.trim_end_matches('.').to_lowercase(), "front center");
        assert_eq!(
            recognize(&Local::new("ru").unwrap(), silence(), cancel)
                .await
                .unwrap(),
            Some(String::new())
        );
    }
}
