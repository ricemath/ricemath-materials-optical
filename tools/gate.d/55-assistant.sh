# Copyright (c) 2026 Kevin J. Rice
step "assistant catalog: examples, search questions, checker self-test and installed resource"
export PYTHONPATH=python
export PYTHONDONTWRITEBYTECODE=1
export RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so"
python3 tools/check_assistant.py pyrmathmaterialsoptical --self-test
python3 tools/check_assistant.py pyrmathmaterialsoptical
cargo test --offline --locked -j 2 --test assistant
# The Python step installed this wheel; read its resource without the source package or library.
env -u PYTHONPATH -u RICEMATH_MATERIALS_OPTICAL_LIB -u RICEMATH_MATERIALS_OPTICAL_PYO3 \
    "$wheel_dir/venv/bin/python" -I tools/python/check_assistant_resource.py
