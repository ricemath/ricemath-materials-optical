#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given eight threads, when fixtures run four times, then serial bits and errors agree."""

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pyrmathmaterialsoptical as api
from test_replay import NAMES, arguments, flatten, read_lines, results_path, same

TIME_LIMIT = 20


def snapshot(row: list[str]) -> tuple:
    """Call a row with fresh arguments and capture exact values or error identity."""
    name = NAMES[int(row[2])]
    suffix = "_f32" if row[1] == "f32" else ""
    args = arguments(name, row[4], suffix)
    if args is None:
        return (None,)
    try:
        result = getattr(api, name + suffix)(*args)
    except api.MaterialsOpticalError as error:
        return type(error), error.status, error.name
    return tuple(struct.pack("<d", value) for value in flatten(name, args, result))


def test_threads_equal_serial_bits() -> None:
    """Given all R rows, when eight workers repeat them, then bits agree within 20 s."""
    started = monotonic()
    rows, end = read_lines(results_path())
    same(bool(rows), second=True)
    same(len(rows), end)
    same({int(row[2]) for row in rows}, set(range(len(NAMES))))
    serial = list(map(snapshot, rows))
    # The C library has no state. Each call makes its own detail struct, and ctypes
    # releases the lock during CDLL calls. Fresh arguments also isolate parser buffers.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for repetition in range(4):
            for index, actual in enumerate(pool.map(snapshot, rows)):
                same(
                    actual,
                    serial[index],
                    f"repeat {repetition}, row {rows[index][1:4]}",
                )
    same(monotonic() - started < TIME_LIMIT, second=True)
