step "Language functions: self-test, coverage and C library exports"
python3 -I tools/check_language_gaps_test.py
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_thinfilm_capi.so
