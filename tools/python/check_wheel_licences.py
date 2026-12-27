"""Usage: check_wheel_licences.py FOLDER

Open each .whl file in FOLDER and check that its *.dist-info/licenses/ folder holds LICENSE-MIT,
LICENSE-APACHE and NOTICE, each equal to the file of the same name in the repository root. Line ends
are compared as LF, because a Windows checkout can change them. Exits 1 on the first problem.
"""

import pathlib
import sys
import zipfile

LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def normal(data: bytes) -> bytes:
    return data.replace(b"\r\n", b"\n")


def problems(wheel: pathlib.Path) -> list[str]:
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        found = []
        for licence in LICENCES:
            own = [n for n in names if n.endswith(".dist-info/licenses/" + licence)]
            if len(own) != 1:
                found.append(f"{licence}: {len(own)} copies in *.dist-info/licenses/")
                continue
            if normal(archive.read(own[0])) != normal((ROOT / licence).read_bytes()):
                found.append(f"{licence}: differs from the root file")
        return found


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    wheels = sorted(pathlib.Path(argv[1]).glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: no .whl file in {argv[1]}", file=sys.stderr)
        return 1
    for wheel in wheels:
        bad = problems(wheel)
        if bad:
            print(f"check_wheel_licences: {wheel.name}: " + "; ".join(bad), file=sys.stderr)
            return 1
        print(f"check_wheel_licences: {wheel.name}: licence files ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
