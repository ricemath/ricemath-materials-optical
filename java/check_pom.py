"""Check java/pom.xml: well formed, Maven Central fields, no dependency, version of Cargo.toml."""

import re
import sys
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path

NS = {"m": "http://maven.apache.org/POM/4.0.0"}
REQUIRED = (
    "m:groupId",
    "m:artifactId",
    "m:version",
    "m:name",
    "m:description",
    "m:url",
    "m:scm/m:url",
    "m:scm/m:connection",
    "m:scm/m:developerConnection",
    "m:developers/m:developer/m:name",
)


def _text(root: ET.Element, path: str) -> str:
    node = root.find(path, NS)
    return (node.text or "").strip() if node is not None else ""


def _identity_problem(root: ET.Element) -> str:
    """Return the first problem with the required fields or coordinates, or an empty string."""
    for path in REQUIRED:
        if not _text(root, path):
            return f"pom.xml lacks {path}"
    group, artifact = _text(root, "m:groupId"), _text(root, "m:artifactId")
    if (group, artifact) != ("com.ricemath", "ricemath-materials-optical"):
        return "pom.xml coordinates must be com.ricemath:ricemath-materials-optical"
    if _text(root, "m:url") != "https://ricemath.com":
        return "pom.xml url must be https://ricemath.com"
    return ""


def _build_problem(root: ET.Element) -> str:
    """Return the first problem with licences, dependencies or plugins, or an empty string."""
    names = [(node.text or "").strip() for node in root.findall("m:licenses/m:license/m:name", NS)]
    has_mit = any("MIT" in n for n in names)
    has_apache = any("Apache" in n for n in names)
    if len(names) != 2 or not has_mit or not has_apache:
        return "pom.xml must name the MIT and Apache-2.0 licences"
    if root.find("m:dependencies", NS) is not None:
        return "pom.xml must have no dependency"
    plugins = {(node.text or "").strip() for node in root.findall(".//m:plugin/m:artifactId", NS)}
    if not {"maven-source-plugin", "maven-javadoc-plugin"} <= plugins:
        return "pom.xml must build the source and javadoc jars"
    return ""


def main(pom_path: str, cargo_path: str) -> str:
    """Return a one-line report, or raise SystemExit with the first problem."""
    try:
        root = ET.ElementTree().parse(pom_path)
        crate = tomllib.loads(Path(cargo_path).read_text(encoding="utf-8"))["package"]["version"]
    except (OSError, KeyError, ET.ParseError, tomllib.TOMLDecodeError) as error:
        sys.exit(f"gate: ERROR: pom.xml: {error}")
    problem = _identity_problem(root) or _build_problem(root)
    pom_version = _text(root, "m:version")
    if not problem and (not re.fullmatch(r"\d+\.\d+\.\d+", crate) or pom_version != crate):
        problem = f"pom.xml version {pom_version} differs from Cargo.toml version {crate}"
    if problem:
        sys.exit(f"gate: ERROR: {problem}")
    return f"pom.xml is well formed, has the Maven Central fields and version {crate}"


if __name__ == "__main__":
    print(main(sys.argv[1], sys.argv[2]))
