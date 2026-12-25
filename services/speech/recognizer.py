"""Offline local speech recognition for short clips."""

import os
from pathlib import Path
from typing import BinaryIO

# Set before the VAD runtime initializes.
os.environ["ORT_DISABLE_TELEMETRY"] = "1"

from faster_whisper import WhisperModel

MODEL = Path(__file__).resolve().parent / ".models" / "tiny"


def load_model() -> WhisperModel:
    # A missing tokenizer would otherwise trigger a download during inference.
    for name in ("config.json", "model.bin", "tokenizer.json", "vocabulary.txt"):
        if not (MODEL / name).is_file():
            raise FileNotFoundError("Run prepare_model.py before transcription.")
    return WhisperModel(
        str(MODEL), device="cpu", compute_type="int8", cpu_threads=2,
        local_files_only=True,
    )


def transcribe(model: WhisperModel, audio: BinaryIO, language: str) -> str:
    segments, _ = model.transcribe(
        audio, language=language, task="transcribe",
        beam_size=1, condition_on_previous_text=False, vad_filter=True,
    )
    return " ".join(segment.text.strip() for segment in segments).strip()
