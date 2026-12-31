# Copyright (c) 2026 Kevin J. Rice
"""Build and install the pyrmathmaterialsoptical wheel with the standard library only.

tools/gate.sh uses this script when the maturin module (or pip) is missing on the box.
The wheel has the same layout as the maturin wheel of python/pyproject.toml: the package
files of python/pyrmathmaterialsoptical/, the C library in _lib/, the compiled pyo3 module
_native_pyo3.abi3.so (built by cargo from python/pyo3/) and the dist-info with the licenses.

    python3 tools/wheel.py build <python dir> <pyo3 module .so> <out dir>
    <venv python> tools/wheel.py install <wheel>
"""

from __future__ import annotations

import base64
import hashlib
import sys
import sysconfig
import tomllib
import zipfile
from pathlib import Path

PACKAGE = "pyrmathmaterialsoptical"
TAG = "cp311-abi3"
PACKAGE_SUFFIXES = (".py", ".pyi", ".typed", ".json")


def _digest(data: bytes) -> str:
    raw = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=")
    return "sha256=" + raw.decode("ascii")


def _metadata(project: dict, readme: str) -> str:
    lines = [
        "Metadata-Version: 2.4",
        f"Name: {project['name']}",
        f"Version: {project['version']}",
        f"Summary: {project['description']}",
        f"License-Expression: {project['license']}",
        f"Requires-Python: {project['requires-python']}",
        f"Keywords: {','.join(project.get('keywords', []))}",
    ]
    lines += [f"Classifier: {c}" for c in project.get("classifiers", [])]
    lines += [f"License-File: {name}" for name in project.get("license-files", [])]
    lines += [f"Project-URL: {k}, {v}" for k, v in project.get("urls", {}).items()]
    lines += ["Description-Content-Type: text/markdown", "", readme]
    return "\n".join(lines)


def build(python_dir: Path, module: Path, out_dir: Path) -> Path:
    """Write the wheel into out_dir and return its path."""
    project = tomllib.loads((python_dir / "pyproject.toml").read_text())["project"]
    name, version = project["name"], project["version"]
    platform = sysconfig.get_platform().replace("-", "_").replace(".", "_")
    wheel = out_dir / f"{name}-{version}-{TAG}-{platform}.whl"
    dist_info = f"{name}-{version}.dist-info"
    package = python_dir / PACKAGE
    files: list[tuple[str, bytes]] = [
        (f"{PACKAGE}/{path.name}", path.read_bytes())
        for path in sorted(package.iterdir())
        if path.is_file() and path.suffix in PACKAGE_SUFFIXES
    ]
    files += [
        (f"{PACKAGE}/_lib/{path.name}", path.read_bytes())
        for path in sorted((package / "_lib").iterdir())
        if path.is_file()
    ]
    files.append((f"{PACKAGE}/_native_pyo3.abi3.so", module.read_bytes()))
    readme = (python_dir / project["readme"]).read_text()
    files.append((f"{dist_info}/METADATA", _metadata(project, readme).encode()))
    wheel_text = (
        "Wheel-Version: 1.0\nGenerator: tools/wheel.py\nRoot-Is-Purelib: false\n"
        f"Tag: {TAG}-{platform}\n"
    )
    files.append((f"{dist_info}/WHEEL", wheel_text.encode()))
    for lic in project.get("license-files", []):
        files.append((f"{dist_info}/licenses/{lic}", (python_dir / lic).read_bytes()))
    record = "".join(f"{arc},{_digest(data)},{len(data)}\n" for arc, data in files)
    record += f"{dist_info}/RECORD,,\n"
    files.append((f"{dist_info}/RECORD", record.encode()))
    with zipfile.ZipFile(wheel, "w", zipfile.ZIP_DEFLATED) as archive:
        for arc, data in files:
            info = zipfile.ZipInfo(arc, date_time=(2026, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            mode = 0o755 if arc.endswith(".so") else 0o644
            info.external_attr = (0o100000 | mode) << 16
            archive.writestr(info, data)
    return wheel


def install(wheel: Path) -> Path:
    """Unpack the wheel into the platlib of the running interpreter and check RECORD."""
    target = Path(sysconfig.get_path("platlib"))
    with zipfile.ZipFile(wheel) as archive:
        record = next(n for n in archive.namelist() if n.endswith(".dist-info/RECORD"))
        for line in archive.read(record).decode().splitlines():
            arc, digest, _size = line.rsplit(",", 2)
            if digest and _digest(archive.read(arc)) != digest:
                msg = f"hash mismatch in {wheel}: {arc}"
                raise SystemExit(msg)
        archive.extractall(target)
    for so in target.glob(f"{PACKAGE}/**/*.so"):
        so.chmod(0o755)
    (target / record).parent.joinpath("INSTALLER").write_text("tools/wheel.py\n")
    return target


def main(argv: list[str]) -> int:
    """Run the build or install command of argv and return the exit status."""
    if len(argv) == 5 and argv[1] == "build":
        print(build(Path(argv[2]), Path(argv[3]), Path(argv[4])))
        return 0
    if len(argv) == 3 and argv[1] == "install":
        print(install(Path(argv[2])))
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
