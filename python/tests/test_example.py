#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the Python document, when checked, then its example and API table agree."""

import re
import subprocess
import sys
from pathlib import Path

import pyrmathmaterialsoptical as api
from test_replay import same

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Extract the nonempty text block immediately after the example marker."""
    marker = f"<!-- expected output of {example} -->"
    block = (
        document.split(marker, 1)[1]
        .lstrip()
        .split("```text\n", 1)[1]
        .split("```", 1)[0]
    )
    same(bool(block.strip()), second=True)
    return block


def test_example_output() -> None:
    """Given the example, when run, then stdout equals the Python and C document blocks."""
    document = (ROOT / "docs/python.md").read_text()
    expected = output_block(document, "python/examples/example.py")
    same(
        expected,
        output_block((ROOT / "docs/c-api.md").read_text(), "capi/examples/example.c"),
    )
    child = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    same(child.stdout, expected)
    same(child.stderr, "")


def test_document_api_and_sections() -> None:
    """Given the document, when read, then required sections and all exports are present."""
    document = (ROOT / "docs/python.md").read_text()
    sections = set(re.findall(r"^## (.+)$", document, re.MULTILINE))
    same(
        {"Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"}
        - sections,
        set(),
    )
    table = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    names = set(
        re.findall(
            r"`([A-Za-z_][A-Za-z_0-9]*)`",
            "\n".join(
                line.split("|", 2)[1]
                for line in table.splitlines()
                if line.startswith("|")
            ),
        ),
    )
    same(set(vars(api)["__all__"]) - names, set())
