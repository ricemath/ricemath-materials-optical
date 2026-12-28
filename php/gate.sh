#!/usr/bin/env bash
# Gate of the PHP package. Run by tools/gate.sh at its end; it works alone in a new clone.
set -euo pipefail
here=${BASH_SOURCE[0]}
case $here in */*) here=${here%/*} ;; *) here=. ;; esac
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
echo "== PHP package: generator, syntax, tests and the example of the page"
if ! php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);'; then
  echo "ERROR: PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2
  exit 1
fi
if ! php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
  echo "ERROR: the PHP extension ffi is not loaded" >&2
  exit 1
fi

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-materials-optical-capi
LIB="$PWD/target/release/libricemath_materials_optical_capi.so"
test -f "$LIB"
mkdir -p target/php

# The replay data is the table tests/data/uncertain_reference.tsv, which the Java step reads in
# the same way. No command of the Java step writes it, so there is nothing to run here.
test -s tests/data/uncertain_reference.tsv

find php -name '*.php' -print0 | xargs -0 -n1 php -l >/dev/null
php_run() { RICEMATH_MATERIALS_OPTICAL_LIB="$LIB" php -d ffi.enable=1 -d error_reporting=-1 "$@"; }

for t in coverage replay errors loader page; do
  echo "-- php/tests/$t.php"
  php_run "php/tests/$t.php"
done

# The coverage test must fail and name a function that has no wrapper and no line in the tsv.
probe=target/php/probe
rm -rf "$probe"
mkdir -p "$probe"
cp capi/include/*.h "$probe/"
echo 'int32_t rm_materialsoptical_bulk_probe(double x);' >> "$probe/ricemath_materialsoptical.h"
if php_run php/tests/coverage.php "$probe" >"$probe/out.txt" 2>&1; then
  echo "ERROR: the coverage test did not fail for a function without a wrapper" >&2
  exit 1
fi
grep -q 'rm_materialsoptical_bulk_probe' "$probe/out.txt"

# The example of the page: run it and compare with the output on the page.
awk '/^```php$/ { block = 1; next } block && /^```$/ { exit } block { print }' php/README.md \
  | sed "s#vendor/autoload.php#$PWD/php/tests/autoload.php#" > target/php/example.php
awk '/^Output:$/ { seen = 1 } seen && /^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  php/README.md > target/php/example-expected.txt
test -s target/php/example.php
test -s target/php/example-expected.txt
php -l target/php/example.php >/dev/null
php_run target/php/example.php > target/php/example-actual.txt
diff -u target/php/example-expected.txt target/php/example-actual.txt

python3 tools/check_pages.py
echo "PHP package: ok"
