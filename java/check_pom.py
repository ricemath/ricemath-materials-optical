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


def main(pom_path: str, cargo_path: str) -> str:
    """Return a one-line report, or raise SystemExit with the first problem."""
    try:
        root = ET.parse(pom_path).getroot()
        crate = tomllib.loads(Path(cargo_path).read_text(encoding="utf-8"))["package"]["version"]
    except (OSError, KeyError, ET.ParseError, tomllib.TOMLDecodeError) as error:
        sys.exit(f"gate: ERROR: pom.xml: {error}")

    def text(path: str) -> str:
        node = root.find(path, NS)
        return (node.text or "").strip() if node is not None else ""

    for path in REQUIRED:
        if not text(path):
            sys.exit(f"gate: ERROR: pom.xml lacks {path}")
    if text("m:groupId") != "com.ricemath" or text("m:artifactId") != "ricemath-materials-optical":
        sys.exit("gate: ERROR: pom.xml coordinates must be com.ricemath:ricemath-materials-optical")
    if text("m:url") != "https://ricemath.com":
        sys.exit("gate: ERROR: pom.xml url must be https://ricemath.com")
    names = [(node.text or "").strip() for node in root.findall("m:licenses/m:license/m:name", NS)]
    if len(names) != 2 or not any("MIT" in n for n in names) or not any("Apache" in n for n in names):
        sys.exit("gate: ERROR: pom.xml must name the MIT and Apache-2.0 licences")
    if root.find("m:dependencies", NS) is not None:
        sys.exit("gate: ERROR: pom.xml must have no dependency")
    plugins = {(node.text or "").strip() for node in root.findall(".//m:plugin/m:artifactId", NS)}
    if not {"maven-source-plugin", "maven-javadoc-plugin"} <= plugins:
        sys.exit("gate: ERROR: pom.xml must build the source and javadoc jars")
    if not re.fullmatch(r"\d+\.\d+\.\d+", crate) or text("m:version") != crate:
        sys.exit(f"gate: ERROR: pom.xml version {text('m:version')} differs from Cargo.toml version {crate}")
    return f"pom.xml is well formed, has the Maven Central fields and version {crate}"


if __name__ == "__main__":
    print(main(sys.argv[1], sys.argv[2]))
