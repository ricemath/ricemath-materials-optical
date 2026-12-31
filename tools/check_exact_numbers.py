# Exact numbers use integer fractions; cited marks measured values, exact-ok marks limits,
# and exact-ok-begin/end marks constant tables with a formula or generator as the reason.
"""Check scoped Rust decimal literals using exact rational arithmetic, without dependencies."""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from fractions import Fraction
from itertools import groupby
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

PASS_CASES = (
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 + 0xFF + 0b1 + 0o7 + 1_000",
    "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
    '"0.1"; // 0.1\n/* outer 0.1 /* inner 0.1 */ 0.1 */ r#"0.3"#',
    "3f64 + 2_f32 + 1_000.5",
    "#[cfg(test)]\n0.3",
    "fn f<'a>(x: &'a f64) {}",
    "1usize + 2isize + 3_u64 + 4_i128 + 0xFF_u8 + 0b1u32 + 0o7i64",
    "pair. /* nested /* 0.1 */ ignored */ 0 + pair.1 /* gap */ .0",
    'b"0.1"; c"0.2"; br##"0.3"##; cr#"0.4"#; r###"0.5"###',
    r"'a'; '0'; '\\'; '\''; '\x31'; '\u{31}'; b'0'; b'\x31';",
    "fn f<'a, 'b>(x: &'a f64, y: &'b f64) {}",
    (
        "// cited-begin: source\n0.1;\n// exact-ok-begin: formula pi\n0.2;\n"
        "// cited-end\n0.3;\n// exact-ok-end\n0.5;"
    ),
    '/*\n#[cfg(test)]\n*/ 0.5; "\n#[cfg(test)]\n"; r#"\n#[cfg(test)]\n"#;',
    '"escaped \\" 0.1"; "backslash \\\\"; 0.5;',
    "0.0009765625",
    "0.000_000_000_000_000_000_867_361_737_988_403_547_205_962_240_695_953_369_140_625",
    "0e-7 + 1. + 2.0E+1_f64 + 1_0e+2 + 0.5_f32; 1..=2; 1.max(2);",
    "// exact-ok: stop limit\n#[cfg(test)]\n// cited:",
)
FAIL_CASES = (
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:",
    "// cited-begin: Smith 1990\n0.1\n// cited-end\n0.1",
    "0.1; // note: cited: x",
    "// exact-ok-begin:",
    "0.5; // cited:   ",
    "0.5; // exact-ok:   ",
    "// cited-begin:   ",
    "// exact-ok-begin:   ",
    "// exact-ok-begin: formula pi\n0.3\n// exact-ok-end\n0.1",
    '"// cited: spoof"; 0.1',
    'r#"// cited-begin: spoof"#; 0.1',
    "/* // cited-begin: spoof */ 0.1",
    "/*\n#[cfg(test)]\n*/ 0.1",
    '"\n#[cfg(test)]\n"; 0.1',
    'r#"\n#[cfg(test)]\n"#; 0.1',
    "1..0.1",
    "1..=0.1",
    "123456789012345678901234567890.1",
    "0.1000000000000000000000000000000000000000000000000000000000000001",
)


# Rust decimal dots cannot precede a range or a method/field identifier.
NUMBER = re.compile(
    r"0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[iu]\w*)?"
    r"|[0-9][0-9_]*(?:\.[0-9][0-9_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?[0-9_]+)?(?:[a-zA-Z_]\w*)?"
)
INTEGER = re.compile(r"[0-9][0-9_]*")
ATOM = re.compile(r"(?P<space>\s+)|(?P<identifier>[^\W\d]\w*)|(?P<symbol>\.\.=|\.\.|.)", re.DOTALL)
RAW = re.compile(r'(?:br|cr|r)(#*)"')
CHAR = re.compile(r"(?:b)?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])'")
MARK = re.compile(r"^(cited(?:-begin)?|exact-ok(?:-begin)?):\s*(.*)$")


@dataclass(frozen=True)
class Token:
    """A relevant Rust token and its original source line."""

    kind: str
    text: str
    line: int


def block_end(text: str, start: int) -> int:
    """Skip a Rust block comment, including nested block comments."""
    depth = 1
    pos = start + 2
    while pos < len(text) and depth:
        pair = text[pos : pos + 2]
        if pair == "/*":
            depth += 1
        elif pair == "*/":
            depth -= 1
        else:
            pos += 1
            continue
        pos += 2
    return pos


def quoted_end(text: str, start: int) -> int:
    """Skip a cooked string, accounting for escaped quotes and backslashes."""
    pos = start + 1
    while pos < len(text):
        if text[pos] == '"':
            return pos + 1
        pos += 2 if text[pos] == "\\" else 1
    return len(text)


def opaque_end(text: str, start: int) -> int | None:
    """Find the end of a comment, string or character; leave lifetimes as code."""
    if text.startswith("/*", start):
        return block_end(text, start)
    raw = RAW.match(text, start)
    if raw:
        closing = '"' + raw[1]
        end = text.find(closing, raw.end())
        return len(text) if end < 0 else end + len(closing)
    if text[start] == '"':
        return quoted_end(text, start)
    if text.startswith(('b"', 'c"'), start):
        return quoted_end(text, start + 1)
    char = CHAR.match(text, start)
    return char.end() if char else None


def test_boundary(text: str, pos: int) -> bool:
    """Recognize a standalone test attribute only when the lexer is in code."""
    if text[pos] != "#":
        return False
    start = text.rfind("\n", 0, pos) + 1
    end = text.find("\n", pos)
    return text[start : len(text) if end < 0 else end].strip() == "#[cfg(test)]"


def next_token(text: str, pos: int, previous: str) -> tuple[str, int]:
    """Consume one code token; tuple indices consume only their integer part."""
    if text[pos].isascii() and text[pos].isdigit():
        pattern = INTEGER if previous == "." else NUMBER
        number = pattern.match(text, pos)
        assert number is not None
        return ("tuple" if previous == "." else "number"), number.end()
    atom = ATOM.match(text, pos)
    assert atom is not None
    assert atom.lastgroup is not None
    return atom.lastgroup, atom.end()


def tokens(text: str) -> Iterator[Token]:
    """Lex comments and numbers, preserving line numbers and ignoring opaque text."""
    pos, line = 0, 1
    previous = ""
    while pos < len(text):
        end = opaque_end(text, pos)
        if end is not None:
            if not text.startswith("/*", pos):
                previous = "opaque"
        elif test_boundary(text, pos):
            return
        elif text.startswith("//", pos):
            end = text.find("\n", pos)
            end = len(text) if end < 0 else end
            yield Token("comment", text[pos + 2 : end].strip(), line)
        else:
            kind, end = next_token(text, pos, previous)
            if kind == "number":
                yield Token(kind, text[pos:end], line)
            if kind != "space":
                previous = text[pos:end]
        line += text.count("\n", pos, end)
        pos = end


def decimal_value(literal: str) -> Fraction | None:
    """Return an exact decimal value, or None for nondecimal and integer tokens."""
    if literal.startswith(("0x", "0o", "0b")):
        return None
    value = literal.replace("_", "")
    floating = value.endswith(("f32", "f64"))
    if floating:
        value = value[:-3]
    if not floating and (
        re.search(r"[iu](?:8|16|32|64|128|size)$", value)
        or not any(char in value for char in ".eE")
    ):
        return None
    return Fraction(value)


def read_marks(comments: list[Token], active: set[str], path: str) -> tuple[bool, list[str]]:
    """Apply comment marks, requiring a reason or source after every colon."""
    inline = False
    errors = []
    for token in comments:
        if token.text in {"cited-end", "exact-ok-end"}:
            active.discard(token.text.removesuffix("-end"))
            continue
        mark = MARK.fullmatch(token.text)
        if not mark:
            continue
        name, reason = mark.groups()
        if not reason.strip():
            errors.append(f"{path}:{token.line}: mark {name}: requires text after the colon")
        elif name.endswith("-begin"):
            active.add(name.removesuffix("-begin"))
        else:
            inline = True
    return inline or bool(active), errors


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for Rust source text."""
    active: set[str] = set()
    errors = []
    for _, group in groupby(tokens(text), key=lambda token: token.line):
        row = list(group)
        allowed, faults = read_marks([t for t in row if t.kind == "comment"], active, path)
        errors.extend(faults)
        if allowed:
            continue
        for token in row:
            value = decimal_value(token.text) if token.kind == "number" else None
            if value is not None and value.denominator & (value.denominator - 1):
                errors.append(
                    f"{path}:{token.line}: literal {token.text} "
                    "is not exact; use a fraction or mark"
                )
    return errors


def self_test() -> None:
    """Exercise every required accepted and refused form in memory."""
    for source in PASS_CASES:
        assert not check_text(source, "case.rs"), source
    for source in FAIL_CASES:
        assert check_text(source, "case.rs"), source
    assert check_text("\n0.3333333333333333", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    assert check_text("// cited-begin: source\n0.1\n// cited-end\n0.1", "case.rs") == [
        "case.rs:4: literal 0.1 is not exact; use a fraction or mark"
    ]
    assert check_text('/*\n0.1\n*/\nr#"0.3"#;\n0.1f32', "case.rs") == [
        "case.rs:5: literal 0.1f32 is not exact; use a fraction or mark"
    ]
    assert check_text("0.5; // cited:", "case.rs") == [
        "case.rs:1: mark cited: requires text after the colon"
    ]
    print("check_exact_numbers self-test: ok")


def main() -> int:
    """Run the in-memory tests or validate the scope."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    root = Path(__file__).resolve().parent.parent
    errors = []
    for name in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: scope path is not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
