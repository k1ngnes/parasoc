"""Explicit setup step. Only model files are downloaded."""

from faster_whisper.utils import download_model

from recognizer import MODEL

if __name__ == "__main__":
    download_model(
        "tiny",
        revision="d90ca5fe260221311c53c58e660288d3deb8d356",
        output_dir=str(MODEL),
    )
