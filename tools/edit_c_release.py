"""One-time edit of c-release.yml. Run once, then delete."""
p = '.github/workflows/c-release.yml'
s = open(p).read()


def e(t, o, sh, st, lv):
    return f"          - target: {t}\n            os: {o}\n            shared: {sh}\n            static: {st}\n            level: {lv}\n"


start = s.index("        include:\n") + len("        include:\n")
end = s.index("    runs-on: ${{ matrix.os }}")
m = ""
m += e("x86_64-unknown-linux-gnu", "ubuntu-24.04", "so", "a", "baseline")
m += e("aarch64-unknown-linux-gnu", "ubuntu-24.04-arm", "so", "a", "baseline")
m += e("x86_64-apple-darwin", "macos-15-intel", "dylib", "a", "baseline")
m += e("aarch64-apple-darwin", "macos-15", "dylib", "a", "baseline")
m += e("x86_64-pc-windows-msvc", "windows-2025", "dll", "lib", "baseline")
m += e("aarch64-pc-windows-msvc", "windows-11-arm", "dll", "lib", "baseline")
for t, o, sh, st in [("x86_64-unknown-linux-gnu", "ubuntu-24.04", "so", "a"), ("x86_64-pc-windows-msvc", "windows-2025", "dll", "lib")]:
    for lv in ("x86-64-v3", "x86-64-v4"):
        m += e(t, o, sh, st, lv)
s = s[:start] + m + s[end:]


def rep(old, new):
    global s
    assert old in s, old
    s = s.replace(old, new, 1)


rep("      TARGET: ${{ matrix.target }}\n", "      TARGET: ${{ matrix.target }}\n      LEVEL: ${{ matrix.level }}\n")
rep('''      - name: Build the C libraries
        run: cargo build --offline --locked --release --target "$TARGET" -p "$LIB_CAPI_PACKAGE"
''', '''      - name: Make the baseline fixture results
        run: |
          unset RUSTFLAGS
          cargo run --locked --quiet -p "$LIB_WASM_PACKAGE" --example "$LIB_REPLAY_EXAMPLE" > "$RUNNER_TEMP/fixture_results.tsv"
      - name: Check the processor level of this runner
        run: |
          rustc -O tests/c-archives/cpu.rs -o "$RUNNER_TEMP/cpu"
          mkdir -p notes
          if "$RUNNER_TEMP/cpu" "$LEVEL" > /dev/null; then
            echo "CAN_RUN=true" >> "$GITHUB_ENV"
          elif [[ "$LEVEL" == x86-64-v4 ]]; then
            echo "CAN_RUN=false" >> "$GITHUB_ENV"
            echo "$TARGET $LEVEL: built and not run" > "notes/$TARGET-$LEVEL.txt"
          else
            echo "ERROR: this runner does not have the level $LEVEL" >&2
            exit 1
          fi
      - name: Build the C libraries
        run: |
          if [[ "$LEVEL" == baseline ]]; then
            unset RUSTFLAGS
          else
            export RUSTFLAGS="-C target-cpu=$LEVEL -C target-feature=-fma"
          fi
          cargo build --offline --locked --release --target "$TARGET" -p "$LIB_CAPI_PACKAGE"
''')
rep("  LIB_HEADER: ricemath", "  LIB_WASM_PACKAGE: ricemath-materials-optical-wasm\n  LIB_REPLAY_EXAMPLE: fixture_results\n  LIB_HEADER: ricemath")
rep('package="${LIB_CAPI_PACKAGE}-${version}-${TARGET}"\n',
    'package="${LIB_CAPI_PACKAGE}-${version}-${TARGET}"\n          if [[ "$LEVEL" != baseline ]]; then package="${package}-${LEVEL}"; fi\n')
rep('if [[ "$TARGET" != x86_64-apple-darwin ]]; then\n            target/capi-smoke-static',
    'if [[ "$TARGET" != x86_64-apple-darwin && "$CAN_RUN" == true ]]; then\n            target/capi-smoke-static')
rep("          $vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath",
    "          $arch = if ($env:TARGET -like 'aarch64*') { 'arm64' } else { 'x64' }\n"
    "          $component = if ($arch -eq 'arm64') { 'Microsoft.VisualStudio.Component.VC.Tools.ARM64' } else { 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64' }\n"
    "          $vs = & $vswhere -latest -products '*' -requires $component -property installationPath")
rep('-arch=x64 && cl /nologo /W3 /I $env:PACKAGE\\include capi\\tests\\smoke.c $env:PACKAGE\\lib\\$($env:LIB_CAPI_FILE).dll.lib /Fe:target\\capi-smoke.exe && target\\capi-smoke.exe"',
    '-arch=$arch -host_arch=$arch && cl /nologo /W3 /I $env:PACKAGE\\include capi\\tests\\smoke.c $env:PACKAGE\\lib\\$($env:LIB_CAPI_FILE).dll.lib /Fe:target\\capi-smoke.exe"\n'
    "          if ($LASTEXITCODE -ne 0) { throw 'C DLL build failed' }\n"
    "          if ($env:CAN_RUN -eq 'true') { & target\\capi-smoke.exe }")
rep("      - name: Pack with stable entry order and timestamps\n", '''      - name: Replay the fixture results on the library of the archive
        if: env.CAN_RUN == 'true'
        run: |
          python -m pip install pytest
          export RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/$PACKAGE/lib/$SHARED"
          export RICEMATH_MATERIALS_OPTICAL_RESULTS="$RUNNER_TEMP/fixture_results.tsv"
          unset RICEMATH_MATERIALS_OPTICAL_PYO3 RICEMATH_MATERIALS_OPTICAL_WHEEL
          PYTHONPATH="$PWD/python" python -m pytest -q -p no:cacheprovider python/tests/test_replay.py
      - name: Pack with stable entry order and timestamps
''')
rep("          name: c-archive-${{ matrix.target }}\n", "          name: c-archive-${{ matrix.target }}-${{ matrix.level }}\n")
rep("          if-no-files-found: error\n", '''          if-no-files-found: error
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        if: env.CAN_RUN == 'false'
        with:
          name: c-note-${{ matrix.target }}-${{ matrix.level }}
          path: notes/*
          if-no-files-found: error
''')
rep("          path: dist\n      - name: Check the tag", '''          path: dist
      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        continue-on-error: true
        with:
          pattern: c-note-*
          merge-multiple: true
          path: notes
      - name: Check the tag''')
rep("aarch64-apple-darwin x86_64-pc-windows-msvc; do",
    "aarch64-apple-darwin x86_64-pc-windows-msvc aarch64-pc-windows-msvc \\\n"
    "            x86_64-unknown-linux-gnu-x86-64-v3 x86_64-unknown-linux-gnu-x86-64-v4 x86_64-pc-windows-msvc-x86-64-v3 x86_64-pc-windows-msvc-x86-64-v4; do")
rep("-eq 5", "-eq 10")
rep('''gh release view "$GITHUB_REF_NAME" || gh release create "$GITHUB_REF_NAME" --verify-tag --title "$GITHUB_REF_NAME" --notes 'Prebuilt C libraries. Verify the archives with SHA256SUMS.txt.\'''',
    '''text='Prebuilt C libraries. Verify the archives with SHA256SUMS.txt.'
          if compgen -G 'notes/*.txt' > /dev/null; then text="$text"$'\\n\\n'"$(cat notes/*.txt)"; fi
          gh release view "$GITHUB_REF_NAME" || gh release create "$GITHUB_REF_NAME" --verify-tag --title "$GITHUB_REF_NAME" --notes "$text"''')
open(p, 'w').write(s)
