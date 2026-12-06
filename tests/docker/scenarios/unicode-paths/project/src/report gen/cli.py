import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import builder  # noqa: E402

if __name__ == "__main__":
    print(builder.report(sys.argv[1] if len(sys.argv) > 1 else "2026"), end="")
