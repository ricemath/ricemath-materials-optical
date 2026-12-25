#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Four threads give the serial bits; the import keeps a free-threaded interpreter without the GIL."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
from test_replay import NAMES, read_lines, results_path, same
from test_threads import snapshot

THREADS = 4
PROBE = """
import sys
before = sys._is_gil_enabled()
if before:
    sys.exit(3)
import pyrmathmaterialsoptical
sys.exit(0 if not sys._is_gil_enabled() else 4)
"""


def test_four_threads_equal_serial_bits() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the serial bits."""
    rows, end = read_lines(results_path())
    same(bool(rows), second=True)
    same(len(rows), end)
    same({int(row[2]) for row in rows}, set(range(len(NAMES))))
    serial = list(map(snapshot, rows))
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        for index, actual in enumerate(pool.map(snapshot, rows)):
            same(actual, serial[index], f"row {rows[index][1:4]}")


def test_import_keeps_the_gil_off() -> None:
    """Given a GIL-free interpreter, when the package is imported, then the GIL stays off."""
    if not hasattr(sys, "_is_gil_enabled"):
        pytest.skip("this Python has no sys._is_gil_enabled")
    status = subprocess.run([sys.executable, "-c", PROBE], check=False).returncode
    if status == 3:
        pytest.skip("the GIL is on before the import (not a free-threaded run)")
    same(status, 0)
