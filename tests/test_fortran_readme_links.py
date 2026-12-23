"""Fortran page link rule: a link to a missing section becomes a code name."""

import importlib.util
import sys
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent
GEN = ROOT / "fortran" / "tools" / "gen_binding.py"


def load() -> ModuleType:
    """Load the generator module from its path."""
    spec = importlib.util.spec_from_file_location("gen_binding", GEN)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules["gen_binding"] = module
    spec.loader.exec_module(module)
    return module


def test_committed_page_is_current() -> None:
    """The regenerated Fortran page equals the committed one."""
    page = ROOT / "fortran" / "README.md"
    assert load().readme() == page.read_text(encoding="utf-8")


def test_missing_section_becomes_code_name() -> None:
    """A link to a section that the page lacks becomes a code name."""
    assert "see `b` now" in load().unlink_missing("### a\nsee [b](#b) now")


def test_present_section_stays_link() -> None:
    """A link to a section that the page holds stays a link."""
    assert "see [b](#b) now" in load().unlink_missing("### a\n### b\nsee [b](#b) now")
