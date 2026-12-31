"""Check the catalog resource from an installed Python package against the documentation."""

from importlib.resources import files
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def main() -> None:
    """Require the installed resource to equal its documentation source byte for byte."""
    source = (ROOT / "docs/assistant/functions.json").read_bytes()
    resource = files("pyrmathmaterialsoptical").joinpath("assistant.json").read_bytes()
    if resource != source:
        message = "assistant.json package resource differs from docs/assistant/functions.json"
        raise SystemExit(message)
    print("assistant: package resource equals documentation")


if __name__ == "__main__":
    main()
