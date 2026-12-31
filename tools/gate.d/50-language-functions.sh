step "languages: each language has the functions of the C header (standard-library check)"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
