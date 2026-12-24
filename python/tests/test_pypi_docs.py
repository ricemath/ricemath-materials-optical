# Copyright (c) 2026 Kevin J. Rice
"""Given the PyPI page documents, when checked, then they exist, link and their examples run."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

from test_replay import same

PYTHON = Path(__file__).resolve().parents[1]
ROOT = PYTHON.parent
BASE = "https://github.com/ricemath/ricemath-materials-optical/blob/main/"
DOCUMENTS = {
    "Install": ("docs/python-install.md", "# Install pyrmathmaterialsoptical"),
    "Wheels": ("docs/python-wheels.md", "# pyrmathmaterialsoptical wheels"),
    "Python notes": (
        "docs/python-notes.md",
        "# pyrmathmaterialsoptical: notes for Python users",
    ),
}
RUN = ("docs/python-install.md", "docs/python-notes.md")


def text(path: str) -> str:
    """Return the text of a repository file."""
    return (ROOT / path).read_text()


def test_documents_exist_with_title() -> None:
    """Given the three documents, when read, then each starts with its `# ` title."""
    for path, title in DOCUMENTS.values():
        same(text(path).splitlines()[0], title)


def test_relative_links_resolve() -> None:
    """Given the three documents, when their relative links are read, then each file exists."""
    checked = 0
    for path, _title in DOCUMENTS.values():
        for link in re.findall(r"\]\(([^)]*)\)", text(path)):
            if link.startswith(("https://", "#")):
                continue
            target = (ROOT / path).parent / link.split("#", 1)[0]
            same((str(target), target.is_file()), (str(target), True))
            checked += 1
    same(checked > 0, second=True)


def test_pyproject_urls() -> None:
    """Given pyproject.toml, when parsed, then the document URLs are absolute on main."""
    urls = tomllib.loads((PYTHON / "pyproject.toml").read_text())["project"]["urls"]
    for key, (path, _title) in DOCUMENTS.items():
        same(urls[key], BASE + path)
    same(urls["Changelog"], BASE + "CHANGELOG.md")
    same((ROOT / "CHANGELOG.md").is_file(), second=True)
    same(all(url.startswith("https://") for url in urls.values()), second=True)


def test_readme_links_documents() -> None:
    """Given python/README.md, when its Install section is read, then it links the documents."""
    readme = (PYTHON / "README.md").read_text()
    install = readme.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    for path, _title in DOCUMENTS.values():
        same(f"]({BASE}{path})" in install, second=True)


def test_no_repository_work_text() -> None:
    """Given the documents, when searched, then no text about the repository work occurs."""
    for path, _title in DOCUMENTS.values():
        for word in ("factory-progress", "dev-0", "owner", "path/to/"):
            same((path, word in text(path)), (path, False))


def test_python_blocks_run() -> None:
    """Given the install guide and the notes, when each python block runs, then it succeeds."""
    ran = 0
    for path in RUN:
        for block in re.findall(
            r"^```python\n(.*?)^```", text(path), re.MULTILINE | re.DOTALL
        ):
            if block.startswith("# not run"):
                continue
            child = subprocess.run(
                [sys.executable, "-"],
                input=block,
                cwd=ROOT,
                capture_output=True,
                text=True,
                check=False,
                timeout=20,
            )
            same((path, block, child.returncode, child.stderr), (path, block, 0, ""))
            ran += 1
    same(ran > len(RUN), second=True)
