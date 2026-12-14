# Copyright (c) 2026 Kevin J. Rice
"""Given the PyPI readme, when checked, then its examples run and its text is fit for PyPI."""

import os
import re
import subprocess
import sys
import textwrap
import tomllib
from pathlib import Path

from test_replay import same

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text()
PAIR = re.compile(
    r"^( *)```python\n((?:(?!\1```).*\n)*)\1```\n\s*(?:Output:\n\s*)?"
    r"^\1```text\n((?:(?!\1```).*\n)*)\1```\n",
    re.MULTILINE,
)
SECTIONS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]
FIELDS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")


def examples() -> list[tuple[str, str]]:
    """Return each (code, printed output) pair of the page, in page order."""
    return [
        (textwrap.dedent(code), textwrap.dedent(out))
        for _, code, out in PAIR.findall(README)
    ]


def test_every_example_output() -> None:
    """Given each page example, when run, then stdout equals the text block after it."""
    pairs = examples()
    same(len(pairs) >= 40, second=True)
    for code, expected in pairs:
        child = subprocess.run(
            [sys.executable, "-"],
            input=code,
            cwd=PYTHON.parent,
            capture_output=True,
            text=True,
            check=False,
            timeout=10,
            env={**os.environ, "PYTHONPATH": str(PYTHON)},
        )
        same((child.returncode, child.stderr), (0, ""))
        same(child.stdout, expected)


def test_sections_in_order() -> None:
    """Given the README, when read, then the title and the sections come in the fixed order."""
    same(README.splitlines()[0], "# pyrmathmaterialsoptical")
    same(re.findall(r"^## (.+)$", README, re.MULTILINE), SECTIONS)
    install = README.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    same("pip install pyrmathmaterialsoptical" in install, second=True)
    same("import pyrmathmaterialsoptical as optical" in install, second=True)
    same(README.rstrip().endswith("<!-- user-page -->"), second=True)
    same("justanyone.com" in README, second=True)


def test_function_sections_complete() -> None:
    """Given each function section, when read, then it has every field of the fixed form."""
    functions = README.split("\n## Functions\n", 1)[1].split("\n## Errors\n", 1)[0]
    parts = re.split(r"^### ", functions, flags=re.MULTILINE)[1:]
    same(len(parts) >= 40, second=True)
    for part in parts:
        same([f for f in FIELDS if f"**{f}:**" not in part], [])
        same(len(PAIR.findall(part.split("**Example:**", 1)[1])), 1)


def test_links_absolute() -> None:
    """Given the README, when its links are read, then each is https:// or inside the page."""
    links = re.findall(r"\]\(([^)]*)\)", README) + re.findall(
        r"<([a-z]+:[^>]*)>", README
    )
    same(bool(links), second=True)
    same([link for link in links if not link.startswith(("https://", "#"))], [])
    anchors = {
        re.sub(r"[^a-z0-9_ -]", "", head.lower()).replace(" ", "-")
        for head in re.findall(r"^#+ (.+)$", README, re.MULTILINE)
    }
    same(
        [link for link in links if link.startswith("#") and link[1:] not in anchors], []
    )


def test_no_repository_work_text() -> None:
    """Given the README, when searched, then no text about the work on the repository occurs."""
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        same(word in README, second=False)


def test_pyproject_metadata() -> None:
    """Given pyproject.toml, when parsed, then it names README.md and has the project URLs."""
    text = (PYTHON / "pyproject.toml").read_text()
    same('readme = "README.md"' in text.splitlines(), second=True)
    project = tomllib.loads(text)["project"]
    same(project["readme"], "README.md")
    same(len(project["description"]) <= 120, second=True)
    keys = {"Documentation", "Homepage", "Issues", "Repository", "Install", "Wheels"}
    same(keys | {"Python notes", "Changelog"}, set(project["urls"]))
    same(
        all(url.startswith("https://") for url in project["urls"].values()), second=True
    )


def test_python_document_install() -> None:
    """Given docs/python.md, when read, then Install has pip and a build from source."""
    document = (PYTHON.parent / "docs/python.md").read_text()
    install = document.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    same("pip install pyrmathmaterialsoptical" in install, second=True)
    same("### Build from source" in install, second=True)
    same("pip wheel" in install, second=True)
    same(re.search(r"not (yet )?published", document, re.IGNORECASE), None)
