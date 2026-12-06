import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def load(path=None):
    """The notes, newest first."""
    notes = json.loads(Path(path or ROOT / "data" / "notes.json").read_text())
    return sorted(notes, key=lambda n: n["created"], reverse=True)


def title():
    env = ROOT / ".env.local"
    if env.exists():
        for line in env.read_text().splitlines():
            if line.startswith("NOTES_TITLE="):
                return line.split("=", 1)[1].strip()
    return "Notes"
