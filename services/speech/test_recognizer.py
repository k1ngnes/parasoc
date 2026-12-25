import io
import unittest
import wave
from pathlib import Path
from unittest.mock import Mock, patch

from recognizer import load_model, transcribe
from worker import MAX_BYTES, recognize


class SetupTests(unittest.TestCase):
    def test_incomplete_install_reports_setup_step(self):
        with patch("recognizer.MODEL", Path("missing-model")):
            with self.assertRaisesRegex(FileNotFoundError, "prepare_model"):
                load_model()


class WorkerTests(unittest.TestCase):
    def test_unsupported_language_never_loads_model(self):
        with patch("worker.load_model") as load:
            self.assertEqual(recognize(b"", "auto"), {"error": "invalid_language"})
            load.assert_not_called()

    def test_worker_forces_selected_language_without_translation(self):
        clip = io.BytesIO()
        with wave.open(clip, "wb") as audio:
            audio.setparams((1, 2, 16000, 0, "NONE", "NONE"))
            audio.writeframes(bytes(32000))
        for code, text in [("en", "Hello"), ("ru", "Привет")]:
            with self.subTest(language=code), patch("worker.load_model") as load:
                method = load.return_value.transcribe
                method.return_value = ([Mock(text=text)], None)
                self.assertEqual(recognize(clip.getvalue(), code), {"text": text})
                self.assertEqual(method.call_args.kwargs["language"], code)
                self.assertEqual(method.call_args.kwargs["task"], "transcribe")

    def test_invalid_or_oversized_input_is_rejected_before_loading_model(self):
        with patch("worker.load_model") as load:
            for data in (b"", b"not a WAV", bytes(MAX_BYTES + 1)):
                self.assertEqual(recognize(data, "en"), {"error": "invalid_audio"})
            load.assert_not_called()

    def test_missing_model_returns_safe_error(self):
        clip = io.BytesIO()
        with wave.open(clip, "wb") as audio:
            audio.setparams((1, 2, 16000, 0, "NONE", "NONE"))
            audio.writeframes(bytes(32000))
        with patch("worker.load_model", side_effect=FileNotFoundError):
            self.assertEqual(recognize(clip.getvalue(), "ru"), {"error": "missing_model"})
        self.assertEqual(recognize(clip.getvalue()[:-2], "ru"), {"error": "invalid_audio"})


class OfflineRecognitionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.model = load_model()

    def test_alsa_speech(self):
        fixture = Path("/usr/share/sounds/alsa/Front_Center.wav")
        if not fixture.is_file():
            self.skipTest("ALSA voice fixture unavailable")
        with fixture.open("rb") as audio:
            text = transcribe(self.model, audio, "en")
        self.assertEqual(text.lower().strip("."), "front center")

    def test_silence_returns_no_text(self):
        clip = io.BytesIO()
        with wave.open(clip, "wb") as audio:
            audio.setparams((1, 2, 48000, 0, "NONE", "NONE"))
            audio.writeframes(bytes(48000 * 2))
        clip.seek(0)
        self.assertEqual(transcribe(self.model, clip, "ru"), "")


if __name__ == "__main__":
    unittest.main()
