# Copyright (c) 2026 Kevin J. Rice
"""Given the PyPI readme, when checked, then its example runs and its text is fit for PyPI."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

from test_replay import same

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text()


def fenced_block(text: str, language: str) -> tuple[str, str]:
    """Return the first fenced block of the language and the text after it."""
    body, rest = text.split(f"```{language}\n", 1)[1].split("```", 1)
    same(bool(body.strip()), second=True)
    return body, rest


def test_example_output() -> None:
    """Given the README example, when run, then stdout equals the text block after it."""
    code, rest = fenced_block(README, "python")
    expected, _ = fenced_block(rest, "text")
    child = subprocess.run(
        [sys.executable, "-"],
        input=code,
        cwd=PYTHON.parent,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    same(child.stdout, expected)
    same(child.stderr, "")


def test_sections_in_order() -> None:
    """Given the README, when read, then the title and the sections come in the fixed order."""
    same(README.splitlines()[0], "# pyrmathmaterialsoptical")
    same(
        re.findall(r"^## (.+)$", README, re.MULTILINE),
        [
            "Install",
            "Example",
            "What you can calculate",
            "Errors and number types",
            "Accuracy",
            "Rust core",
            "Licence",
        ],
    )
    install = README.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    same("pip install pyrmathmaterialsoptical" in install, second=True)
    same("https://crates.io/crates/ricemath-materials-optical" in README, second=True)
    same("`MIT OR Apache-2.0`" in README.split("## Licence\n", 1)[1], second=True)


def test_links_absolute() -> None:
    """Given the README, when its links are read, then every link starts with https://."""
    links = re.findall(r"\]\(([^)]*)\)", README) + re.findall(r"<([a-z]+:[^>]*)>", README)
    same(bool(links), second=True)
    same([link for link in links if not link.startswith("https://")], [])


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
    same(all(url.startswith("https://") for url in project["urls"].values()), second=True)


def test_python_document_install() -> None:
    """Given docs/python.md, when read, then Install has pip and a build from source."""
    document = (PYTHON.parent / "docs/python.md").read_text()
    install = document.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    same("pip install pyrmathmaterialsoptical" in install, second=True)
    same("### Build from source" in install, second=True)
    same("pip wheel" in install, second=True)
    same(re.search(r"not (yet )?published", document, re.IGNORECASE), None)
