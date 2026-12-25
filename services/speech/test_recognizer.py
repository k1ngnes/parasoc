import io
import unittest
import wave
from pathlib import Path
from unittest.mock import patch

from recognizer import load_model, transcribe


class SetupTests(unittest.TestCase):
    def test_incomplete_install_reports_setup_step(self):
        with patch("recognizer.MODEL", Path("missing-model")):
            with self.assertRaisesRegex(FileNotFoundError, "prepare_model"):
                load_model()


class OfflineRecognitionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.model = load_model()

    def test_alsa_speech(self):
        fixture = Path("/usr/share/sounds/alsa/Front_Center.wav")
        if not fixture.is_file():
            self.skipTest("ALSA voice fixture unavailable")
        with fixture.open("rb") as audio:
            text = transcribe(self.model, audio)
        self.assertEqual(text.lower().strip("."), "front center")

    def test_silence_returns_no_text(self):
        clip = io.BytesIO()
        with wave.open(clip, "wb") as audio:
            audio.setparams((1, 2, 48000, 0, "NONE", "NONE"))
            audio.writeframes(bytes(48000 * 2))
        clip.seek(0)
        self.assertEqual(transcribe(self.model, clip), "")


if __name__ == "__main__":
    unittest.main()
