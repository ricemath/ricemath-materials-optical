# Copyright (c) 2026 Kevin J. Rice
"""Four threads give the serial bits; the import keeps a free-threaded Python without the GIL."""

import multiprocessing
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
from test_replay import NAMES, read_lines, results_path, same
from test_threads import snapshot

THREADS = 4
GIL_ON_CODE = 3
# Exit code 3: the GIL is on before the import. Exit code 4: the import turned the GIL on.
PROBE = """
import sys
if sys._is_gil_enabled():
    sys.exit(3)
import pyrmathmaterialsoptical
sys.exit(4 if sys._is_gil_enabled() else 0)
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
    # A fresh interpreter, so the package is not imported before the first check.
    child = multiprocessing.get_context("spawn").Process(target=exec, args=(PROBE,))
    child.start()
    child.join()
    if child.exitcode == GIL_ON_CODE:
        pytest.skip("the GIL is on before the import (not a free-threaded run)")
    same(child.exitcode, 0)
