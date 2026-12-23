#!/usr/bin/env bash
# Install a JDK 22 (Eclipse Temurin) on a GitHub runner and put it on PATH.
# Usage: install-jdk.sh <adoptium-os: linux|mac|windows> <adoptium-arch: x64|aarch64>
# The sha256 comes from the Adoptium asset record of the same release and is checked before unpacking.
set -euo pipefail
os="$1"
arch="$2"
work="$(mktemp -d "${RUNNER_TEMP:-/tmp}/jdk-XXXXXX")"
record="$work/asset.json"
curl --fail --silent --show-error --location \
  "https://api.adoptium.net/v3/assets/latest/22/hotspot?architecture=${arch}&os=${os}&image_type=jdk&vendor=eclipse" \
  --output "$record"
link="$(jq -r '.[0].binary.package.link' "$record")"
sha="$(jq -r '.[0].binary.package.checksum' "$record")"
if [[ -z "$link" || "$link" == null || -z "$sha" || "$sha" == null ]]; then
  echo "::error::No Temurin 22 package for ${os}/${arch}" >&2
  exit 1
fi
archive="$work/jdk.${link##*.}"
curl --fail --silent --show-error --location "$link" --output "$archive"
actual="$(python -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$archive")"
if [[ "$actual" != "$sha" ]]; then
  echo "::error::JDK checksum differs: $actual is not $sha" >&2
  exit 1
fi
mkdir -p "$work/jdk"
if [[ "$archive" == *.zip ]]; then
  python -m zipfile -e "$archive" "$work/jdk"
else
  tar -xzf "$archive" -C "$work/jdk"
fi
java_bin="$(find "$work/jdk" -type f \( -name java -o -name java.exe \) -path '*/bin/*' | head -n 1)"
home="$(dirname "$(dirname "$java_bin")")"
echo "JAVA_HOME=$home" >> "$GITHUB_ENV"
echo "$home/bin" >> "$GITHUB_PATH"
