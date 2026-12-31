step "Assistant catalogue: coverage, examples, search and installed wheel resource"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_THINFILM_LIB="$PWD/target/release/libricemath_thinfilm_capi.so" python3 tools/check_assistant.py pyrmaththinfilm --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_THINFILM_LIB="$PWD/target/release/libricemath_thinfilm_capi.so" python3 tools/check_assistant.py pyrmaththinfilm
ASSISTANT_PYTHON="$PWD/target/wheel-venv/bin/python" RICEMATH_THINFILM_LIB="$PWD/target/release/libricemath_thinfilm_capi.so" node --test tests/assistant.test.mjs
