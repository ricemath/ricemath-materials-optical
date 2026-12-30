# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import sys


def state() -> bool:
    """Return True when the GIL is on (a Python without the call always has it)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import left the GIL as it was, and off for a free-threaded Python."""
    if free_threaded:
        return before is False and after is False
    return before == after


def main() -> None:
    """Read the state, import the package, read the state again, and print both."""
    before = state()
    importlib.import_module("pyrmathmaterialsoptical")

    print(before, state())


if __name__ == "__main__":
    main()
