step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --self-test
python3 -I tools/gen_number_forms.py --check --complete
