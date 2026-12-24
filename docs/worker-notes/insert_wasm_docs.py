"""Insert the measured-input sections into wasm/js/README.md and docs/wasm.md (idempotent).

Run: python3 -I tools/insert_wasm_docs.py <readme-section.md> <wasm-section.md>
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent


def insert(path: Path, before: str, section: str) -> None:
    text = path.read_text()
    if section.split("\n", 1)[0] in text:
        return
    path.write_text(text.replace(before, section + before, 1))


insert(ROOT / "wasm/js/README.md", "## Errors\n", Path(sys.argv[1]).read_text())
insert(ROOT / "docs/wasm.md", "### Error class\n", Path(sys.argv[2]).read_text())
tests = ROOT / "wasm/tests/readme.mjs"
text = tests.read_text()
if "Uncertain inputs" not in text:
    tests.write_text(text.replace("'## Functions',", "'## Functions', '## Uncertain inputs',", 1))
