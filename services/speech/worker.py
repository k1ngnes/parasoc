"""One private request per process. Never log audio or transcripts."""

import io
import json
import sys
import wave

from recognizer import load_model, transcribe

MAX_BYTES = 192000 * 10 * 2 + 44


def recognize(payload: bytes, language: str) -> dict[str, str]:
    if language not in ("en", "ru"):
        return {"error": "invalid_language"}
    if len(payload) > MAX_BYTES:
        return {"error": "invalid_audio"}
    try:
        with wave.open(io.BytesIO(payload)) as clip:
            rate = clip.getframerate()
            frames = clip.getnframes()
            if not (
                clip.getnchannels() == 1
                and clip.getsampwidth() == 2
                and 8000 <= rate <= 192000
                and 0 < frames <= rate * 10
                and len(clip.readframes(frames)) == frames * 2
            ):
                return {"error": "invalid_audio"}
    except (wave.Error, EOFError):
        return {"error": "invalid_audio"}

    try:
        model = load_model()
    except FileNotFoundError:
        return {"error": "missing_model"}
    return {"text": transcribe(model, io.BytesIO(payload), language)}


if __name__ == "__main__":
    try:
        language = sys.argv[1] if len(sys.argv) == 2 else ""
        result = recognize(sys.stdin.buffer.read(MAX_BYTES + 1), language)
    except Exception:
        result = {"error": "recognition_failed"}
    print(json.dumps(result))
