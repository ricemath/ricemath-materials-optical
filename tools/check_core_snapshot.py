#!/usr/bin/env python3
"""Check vendor/generated/num-core against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default vendor/generated/num-core)
       check_core_snapshot.py --self-test
Each `file <sha256> <path>` line must match a regular file; a missing, extra, changed or
linked file is refused and named.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def check(folder):
    problems = []
    listed = {}
    try:
        with open(os.path.join(folder, "SNAPSHOT"), encoding="utf-8") as fh:
            lines = fh.read().splitlines()
    except OSError as error:
        return [f"SNAPSHOT: {error}"]
    for line in lines:
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            listed[parts[2]] = parts[1]
    found = set()
    for root, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder)
            if os.path.islink(full):
                problems.append(f"{rel}: linked file")
            elif name in files:
                found.add(rel)
    found.discard("SNAPSHOT")
    for rel, digest in sorted(listed.items()):
        full = os.path.join(folder, rel)
        if os.path.islink(full):
            continue
        if rel not in found:
            problems.append(f"{rel}: missing")
            continue
        with open(full, "rb") as fh:
            if hashlib.sha256(fh.read()).hexdigest() != digest:
                problems.append(f"{rel}: changed")
    for rel in sorted(found - set(listed)):
        problems.append(f"{rel}: extra")
    return problems


def self_test():
    base = os.path.join("target", "check_core_snapshot_selftest")
    shutil.rmtree(base, ignore_errors=True)
    try:
        def fresh(name):
            dest = os.path.join(base, name)
            shutil.copytree(DEFAULT, dest)
            return dest

        if check(fresh("ok")):
            return "clean copy refused"
        changed = fresh("changed")
        target = os.path.join(changed, "src", "measured.rs")
        with open(target, "ab") as fh:
            fh.write(b" ")
        out = check(changed)
        if not any("src/measured.rs" in p and "changed" in p for p in out):
            return "changed file not named"
        missing = fresh("missing")
        os.remove(os.path.join(missing, "src", "measured.rs"))
        if not any("missing" in p for p in check(missing)):
            return "missing file not found"
        extra = fresh("extra")
        with open(os.path.join(extra, "extra.txt"), "w", encoding="utf-8") as fh:
            fh.write("x")
        if not any("extra" in p for p in check(extra)):
            return "extra file not found"
        linked = fresh("linked")
        os.symlink("Cargo.toml", os.path.join(linked, "link.txt"))
        if not any("linked" in p for p in check(linked)):
            return "linked file not found"
    finally:
        shutil.rmtree(base, ignore_errors=True)
    return None


def main(argv):
    if argv[1:] == ["--self-test"]:
        err = self_test()
        if err:
            print(f"check_core_snapshot self-test failed: {err}")
            return 1
        print("check_core_snapshot self-test ok")
        return 0
    folder = argv[1] if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
