"""Check vendor/generated/num-core against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default vendor/generated/num-core)
       check_core_snapshot.py --self-test
Each `file <sha256> <path>` line must match a regular file; a missing, extra, changed or
linked file is refused and named.
"""

import hashlib
import shutil
import sys
from pathlib import Path

DEFAULT = "vendor/generated/num-core"
SELF_TEST_DIR = "target/check_core_snapshot_selftest"


def read_listed(folder: Path) -> dict[str, str]:
    """Return path -> sha256 from the `file` lines of SNAPSHOT."""
    listed: dict[str, str] = {}
    for line in (folder / "SNAPSHOT").read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            listed[parts[2]] = parts[1]
    return listed


def scan(folder: Path) -> tuple[set[str], list[str]]:
    """Return the regular files below the folder and the problems of linked entries."""
    found: set[str] = set()
    problems: list[str] = []
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if path.is_symlink():
            problems.append(f"{rel}: linked file")
        elif path.is_file():
            found.add(rel)
    found.discard("SNAPSHOT")
    return found, problems


def check(folder: Path) -> list[str]:
    """Return the problems of the folder; an empty list means it matches SNAPSHOT."""
    try:
        listed = read_listed(folder)
    except OSError as error:
        return [f"SNAPSHOT: {error}"]
    found, problems = scan(folder)
    for rel, digest in sorted(listed.items()):
        if rel not in found:
            if not (folder / rel).is_symlink():
                problems.append(f"{rel}: missing")
        elif hashlib.sha256((folder / rel).read_bytes()).hexdigest() != digest:
            problems.append(f"{rel}: changed")
    problems.extend(f"{rel}: extra" for rel in sorted(found - set(listed)))
    return problems


def expect(folder: Path, text: str) -> bool:
    """Return True when a problem line of the folder contains the text."""
    return any(text in problem for problem in check(folder))


def self_test() -> str | None:
    """Return an error text, or None when the checks refuse each bad copy."""
    base = Path(SELF_TEST_DIR)
    shutil.rmtree(base, ignore_errors=True)
    try:

        def fresh(name: str) -> Path:
            dest = base / name
            shutil.copytree(DEFAULT, dest)
            return dest

        result = None
        if check(fresh("ok")):
            result = "clean copy refused"
        changed = fresh("changed")
        with (changed / "src" / "measured.rs").open("ab") as handle:
            handle.write(b" ")
        if not expect(changed, "src/measured.rs: changed"):
            result = "changed file not named"
        missing = fresh("missing")
        (missing / "src" / "measured.rs").unlink()
        if not expect(missing, "src/measured.rs: missing"):
            result = "missing file not named"
        extra = fresh("extra")
        (extra / "extra.txt").write_text("x", encoding="utf-8")
        if not expect(extra, "extra.txt: extra"):
            result = "extra file not named"
        linked = fresh("linked")
        (linked / "link.txt").symlink_to("Cargo.toml")
        if not expect(linked, "link.txt: linked file"):
            result = "linked file not named"
    finally:
        shutil.rmtree(base, ignore_errors=True)
    return result


def main(argv: list[str]) -> int:
    """Run the check or the self-test; return the exit code."""
    if argv[1:] == ["--self-test"]:
        error = self_test()
        if error:
            sys.stdout.write(f"check_core_snapshot self-test failed: {error}\n")
            return 1
        sys.stdout.write("check_core_snapshot self-test ok\n")
        return 0
    problems = check(Path(argv[1] if len(argv) > 1 else DEFAULT))
    for problem in problems:
        sys.stdout.write(f"check_core_snapshot: {problem}\n")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
