from pathlib import Path

def data_path() -> Path:
    return Path(__file__).resolve().parents[1] / "data" / "daily"
