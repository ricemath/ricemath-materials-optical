"""Fortran page link rule: a link to a missing section becomes a code name."""

import importlib.util
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GEN = ROOT / "fortran" / "tools" / "gen_binding.py"


def load():
    spec = importlib.util.spec_from_file_location("gen_binding", GEN)
    module = importlib.util.module_from_spec(spec)
    sys.modules["gen_binding"] = module
    spec.loader.exec_module(module)
    return module


def test_committed_page_is_current():
    done = subprocess.run([sys.executable, "-I", str(GEN), "--check"], cwd=ROOT, check=False)
    assert done.returncode == 0


def test_missing_section_becomes_code_name():
    assert "see `b` now" in load().unlink_missing("### a\nsee [b](#b) now")


def test_present_section_stays_link():
    assert "see [b](#b) now" in load().unlink_missing("### a\n### b\nsee [b](#b) now")
