# Copyright (c) 2026 Kevin J. Rice
step "assistant catalog: examples, search questions, checker self-test and installed resource"
export PYTHONPATH=python
export PYTHONDONTWRITEBYTECODE=1
export RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so"
python3 tools/check_assistant.py pyrmathmaterialsoptical --self-test
python3 tools/check_assistant.py pyrmathmaterialsoptical
ASSISTANT_WHEEL_PYTHON="$PWD/$wheel_dir/venv/bin/python" \
    cargo test --offline --locked -j 2 --test assistant
