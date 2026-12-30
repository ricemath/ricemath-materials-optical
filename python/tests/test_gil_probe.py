# Copyright (c) 2026 Kevin J. Rice
"""Given a fresh process, when the package is imported, then the GIL state does not change."""

import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare

ROOT = Path(__file__).resolve().parents[2]
FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, then the two values agree and are False when free-threaded."""
    done = subprocess.run(
        [sys.executable, "python/tests/gil_probe.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    before, after = (word == "True" for word in done.stdout.split())
    assert compare(before=before, after=after, free_threaded=FREE)
    if FREE:
        assert before is False
        assert after is False


def test_compare_finds_a_wrong_pair() -> None:
    """Given a pair that differs, then the compare function says no."""
    assert not compare(before=False, after=True, free_threaded=False)
    assert not compare(before=True, after=False, free_threaded=False)
    assert not compare(before=True, after=True, free_threaded=True)
    assert not compare(before=False, after=True, free_threaded=True)
    assert compare(before=True, after=True, free_threaded=False)
    assert compare(before=False, after=False, free_threaded=True)
