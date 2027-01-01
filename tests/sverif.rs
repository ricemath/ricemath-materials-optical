//! Release verification: independent fixture evidence, edge checks and documented regressions.
mod common;
mod tool_present;
use core::fmt::Write as _;
use ricemath_materials_optical::{Error, Float, MATERIALS, photon_energy_ev, refractive_index};

#[test]
fn given_materials_when_looked_up_then_names_and_ranges_are_consistent() {
    assert_eq!(MATERIALS.len(), 13);
    for (index, record) in MATERIALS.iter().enumerate() {
        assert_eq!(ricemath_materials_optical::find(record.name), Some(record));
        assert_eq!(ricemath_materials_optical::material(index), Some(record));
        assert_ne!(record.references, "");
        assert!((1..=9).contains(&record.formula));
        for lambda in [record.range_um[0] * 0.999, record.range_um[1] * 1.001] {
            assert!(matches!(
                refractive_index(record, lambda),
                Err(Error::InvalidInput {
                    name: "lambda_um",
                    ..
                })
            ));
        }
    }
}

#[test]
fn given_extreme_positive_inputs_when_converted_then_finite_or_no_value() {
    for lambda in [f64::from_bits(1), f64::MIN_POSITIVE, f64::MAX] {
        match photon_energy_ev(lambda) {
            Ok(value) => assert!(value.is_finite()),
            Err(error) => assert!(matches!(error, Error::NoValue { .. })),
        }
    }
    for lambda in [f32::from_bits(1), f32::MIN_POSITIVE, f32::MAX] {
        match photon_energy_ev(lambda) {
            Ok(value) => assert!(value.is_finite()),
            Err(error) => assert!(matches!(error, Error::NoValue { .. })),
        }
    }
    assert!(matches!(
        photon_energy_ev(f32::INFINITY),
        Err(Error::InvalidInput {
            name: "lambda_um",
            ..
        })
    ));
}

#[test]
fn given_existing_independent_oracles_when_replayed_then_energy_matches_both_types() {
    let counts = common::replay::<f64, _>("photon_energy_ev", |a, _| {
        photon_energy_ev(a[0]).map(common::one)
    })
    .counts();
    assert!(counts.0 > 0 && counts.1 > 0 && counts.2 > 0);
}

#[test]
fn given_report_when_read_then_each_statement_has_a_verdict() {
    if !repository_audit_available() {
        return;
    }
    let report = repo_text("docs/sverif/report.md");
    let row = |id: &str| {
        report
            .lines()
            .filter(|s| s.starts_with(&format!("| {id} |")))
            .count()
    };
    for line in repo_text("docs/sverif/dod.md")
        .lines()
        .filter(|s| s.starts_with("| D"))
    {
        let id = line.split('|').nth(1).unwrap().trim();
        assert_eq!(row(id), 1, "{id}");
    }
    let mut audits = AUDITS.iter();
    for line in report.lines().filter(|line| line.starts_with("| D")) {
        let fields: Vec<_> = line.split('|').map(str::trim).collect();
        assert!(matches!(fields[2], "yes" | "no" | "SKIPPED"), "{line}");
        assert!(!fields[3].is_empty(), "missing evidence: {line}");
        // The F3 audit rows carry the verdict and gap count of their check.
        let Some((_, check)) = audits.clone().find(|a| a.0 == fields[1]) else {
            continue;
        };
        let gaps = check();
        let verdict = if gaps.is_empty() { "yes" } else { "no" };
        assert_eq!(fields[2], verdict, "{line}: {gaps:#?}");
        let evidence = format!("audit: {} gaps", gaps.len());
        assert!(fields[3].contains(&evidence), "{evidence}: {gaps:#?}");
        audits.next();
    }
    assert_eq!(audits.count(), 0, "every F3 audit has a report row");
    // D4.1, D4.6, D4.10, D4.15 and D4.20 have a verdict and name an existing fresh test.
    let source = repo_text("tests/sverif.rs");
    for id in ["D4.1", "D4.6", "D4.10", "D4.15", "D4.20"] {
        let line = report
            .lines()
            .find(|s| s.starts_with(&format!("| {id} |")))
            .unwrap();
        let fields: Vec<_> = line.split('|').collect();
        assert!(matches!(fields[2].trim(), "yes" | "no"), "{line}");
        let test = fields[3]
            .trim()
            .strip_prefix("tests/sverif.rs::")
            .and_then(|rest| rest.split(':').next())
            .unwrap_or_else(|| panic!("no test name: {line}"));
        assert!(source.contains(&format!("fn {test}()")), "{id}: {test}");
    }
    assert!(report.lines().last().unwrap().starts_with("SVERIF: "));
}

#[test]
fn given_published_coefficients_when_f32_evaluated_then_rounds_once() {
    for record in &MATERIALS {
        for lambda in [0.271_f32, 0.537, 1.731, 3.193] {
            if !((record.range_um[0]..=record.range_um[1]).contains(&f64::from(lambda))) {
                continue;
            }
            let actual = refractive_index(record, lambda).unwrap();
            let expected =
                <f32 as Float>::from_f64(refractive_index(record, f64::from(lambda)).unwrap());
            assert_eq!(
                actual.to_bits(),
                expected.to_bits(),
                "{} at {lambda}: actual {actual}, D45 {expected}",
                record.name
            );
        }
    }
}

fn rounded_key<T: Float>(text: &str) -> Vec<u64> {
    text.split(',')
        .map(|v| T::from_f64(v.parse().unwrap()).to_f64().to_bits())
        .collect()
}

fn coefficients<T: Copy, const N: usize>(args: &[T]) -> [T; N] {
    core::array::from_fn(|i| args[i + 1])
}

fn fresh_call<T: Float>(name: &str, a: &[T], text: &str) -> Result<Vec<T>, Error> {
    use ricemath_materials_optical as o;
    let pairs = |start| common::rows_of::<T, 2>(&a[start..]);
    let scalar = match name {
        "cauchy" => o::cauchy(a[0], a[1], &pairs(2)),
        "conrady" => o::conrady(a[0], a[1], a[2], a[3]),
        "herzberger" => o::herzberger(a[0], &coefficients(a)),
        "polynomial" => o::polynomial(a[0], a[1], &pairs(2)),
        "formula4" => o::formula4(a[0], &coefficients(a)),
        "gas" => o::gas(a[0], a[1], &pairs(2)),
        "retro" => o::retro(a[0], &coefficients(a)),
        "exotic" => o::exotic(a[0], &coefficients(a)),
        "sellmeier" => o::sellmeier(a[0], a[1], &pairs(2)),
        "sellmeier2" => o::sellmeier2(a[0], a[1], &pairs(2)),
        "evaluate" => o::evaluate(u8::try_from(common::index(text)).unwrap(), &a[2..], a[1]),
        "refractive_index" => refractive_index(&MATERIALS[common::index(text)], a[1]),
        "absorption_coefficient" => o::absorption_coefficient(a[0], a[1]),
        "photon_energy_ev" => photon_energy_ev(a[0]),
        "wavelength_um" => o::wavelength_um(a[0]),
        "group_index" => o::group_index(a[0], a[1], a[2]),
        "group_velocity_dispersion" => o::group_velocity_dispersion(a[0], a[1]),
        "dispersion_parameter" => o::dispersion_parameter(a[0], a[1]),
        "abbe_number" => o::abbe_number(a[0], a[1], a[2]),
        "extinction_coefficient" => o::optical::extinction_coefficient(a[0], a[1]),
        "wavenumber_per_cm" => o::optical::wavenumber_per_cm(a[0]),
        "wavelength_from_wavenumber_um" => o::optical::wavelength_from_wavenumber_um(a[0]),
        "frequency_thz" => o::optical::frequency_thz(a[0]),
        "wavelength_from_frequency_um" => o::optical::wavelength_from_frequency_um(a[0]),
        "kk_eps1" => o::tabulated::kk_eps1(a[0], a[1], &pairs(2)),
        _ => return fresh_multiple(name, a),
    };
    scalar.map(|v| vec![v])
}

fn fresh_multiple<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_materials_optical as o;
    let pairs = |start| common::rows_of::<T, 2>(&a[start..]);
    let triples = |start| common::rows_of::<T, 3>(&a[start..]);
    let derivative = match name {
        "sellmeier_derivatives" => o::sellmeier_derivatives(a[0], a[1], &pairs(2)),
        "cauchy_derivatives" => o::cauchy::cauchy_derivatives(a[0], a[1], &pairs(2)),
        "conrady_derivatives" => o::cauchy::conrady_derivatives(a[0], a[1], a[2], a[3]),
        "herzberger_derivatives" => o::cauchy::herzberger_derivatives(a[0], &coefficients(a)),
        "polynomial_derivatives" => o::polynomial::polynomial_derivatives(a[0], a[1], &pairs(2)),
        "formula4_derivatives" => o::polynomial::formula4_derivatives(a[0], &coefficients(a)),
        "gas_derivatives" => o::forms::gas_derivatives(a[0], a[1], &pairs(2)),
        "retro_derivatives" => o::forms::retro_derivatives(a[0], &coefficients(a)),
        "exotic_derivatives" => o::forms::exotic_derivatives(a[0], &coefficients(a)),
        _ => {
            let z = match name {
                "drude" => o::drude(a[0], a[1], a[2], a[3]),
                "lorentz" => o::lorentz(a[0], a[1], &triples(2)),
                "drude_lorentz" => o::drude_lorentz(a[0], a[1], a[2], a[3], &triples(4)),
                "brendel_bormann" => {
                    o::brendel_bormann(a[0], a[1], a[2], a[3], &common::rows_of::<T, 4>(&a[4..]))
                }
                "nk_from_permittivity" => o::nk_from_permittivity(o::Complex::new(a[0], a[1])),
                "permittivity_from_nk" => o::permittivity_from_nk(a[0], a[1]),
                "interpolate_nk" => o::interpolate_nk(a[0], &common::rows_of::<T, 3>(&a[1..])),
                "tauc_lorentz" => o::oscillator::tauc_lorentz(a[0], a[1], a[2], a[3], a[4], a[5]),
                _ => panic!("unrecognized fresh function {name}"),
            }?;
            return Ok(vec![z.re, z.im]);
        }
    };
    derivative.map(|v| v.to_vec())
}

fn numbers(text: &str) -> Vec<f64> {
    text.split(',').map(|v| v.parse().unwrap()).collect()
}

fn meets_bounds<T: Float>(fields: &[&str], got: &[T]) -> bool {
    let oracle = numbers(fields[3]);
    let scale = numbers(fields[4]);
    let k: f64 = fields[5].parse().unwrap();
    assert!(k.is_finite() && k >= 16.0 && k.log2().fract().abs() <= f64::EPSILON);
    assert_eq!(oracle.len(), scale.len());
    assert_eq!(oracle.len(), got.len());
    let external = (fields[6] != "-").then(|| numbers(fields[6]));
    if let Some(x) = &external {
        assert_eq!(x.len(), got.len());
    }
    got.iter().enumerate().all(|(i, y)| {
        let bound = k * (T::EPSILON.to_f64() * scale[i] + T::MIN_POSITIVE.to_f64());
        let actual = y.to_f64();
        scale[i].is_finite()
            && scale[i] >= 0.0
            && (actual - oracle[i]).abs() <= bound
            && external.as_ref().is_none_or(|x| {
                (x[i] - oracle[i]).abs() <= 1e-9 * scale[i]
                    && (actual - x[i]).abs() <= bound + 1e-9 * scale[i]
            })
    })
}

fn exact_call(name: &str, text: &str) -> String {
    use ricemath_materials_optical as o;
    match name {
        "material" | "find" => {
            // The generator supplies fresh out-of-range indices and absent names.
            let absent = if name == "material" {
                o::material(common::index(text)).is_none()
            } else {
                o::find(&common::unescape(text)).is_none()
            };
            assert!(absent, "unexpected lookup result: {text}");
            "none".to_string()
        }
        "parse_formula" => {
            let source = common::unescape(text);
            let e = o::parse_formula::<f64>(&source).unwrap();
            format!(
                "{}|{}|{}|{}|{}",
                e.formula,
                e.count,
                common::hex(&e.range_um),
                common::hex(&e.coefficients),
                e.references
            )
        }
        "parse_tabulated" => {
            let (len, escaped) = text.split_once(',').unwrap();
            let source = common::unescape(escaped);
            let mut out = vec![[0.0; 3]; len.parse().unwrap()];
            let count = o::parse_tabulated(&source, &mut out).unwrap();
            format!(
                "{count}|{}",
                common::hex(&out[..count].iter().flatten().copied().collect::<Vec<_>>())
            )
        }
        _ => panic!("unrecognized exact function {name}"),
    }
}

fn reference_rows<T: Float>() -> Vec<Vec<String>> {
    let suffix = if T::MANTISSA_DIGITS == 24 { "_f32" } else { "" };
    let paths = [format!("fixtures/values{suffix}.tsv")].into_iter().chain(
        [
            "cauchy_derivatives",
            "forms_derivatives",
            "polynomial_derivatives",
            "optical_units",
            "tauc_lorentz",
            "kk_table",
        ]
        .map(|name| format!("data/{name}{suffix}.tsv")),
    );
    paths
        .flat_map(|path| {
            std::fs::read_to_string(format!("{}/tests/{path}", env!("CARGO_MANIFEST_DIR")))
                .unwrap()
                .lines()
                .filter(|l| !l.starts_with('#'))
                .skip(1)
                .map(|l| l.split('\t').map(str::to_string).collect())
                .collect::<Vec<_>>()
        })
        .collect()
}

fn replay_fresh<T: Float>(fields: &[&str]) {
    {
        let reference = reference_rows::<T>();
        let same: Vec<_> = reference.iter().filter(|r| r[0] == fields[0]).collect();
        let identity = rounded_key::<T>(fields[1]);
        assert!(same.iter().all(|r| rounded_key::<T>(&r[1]) != identity));
        let limit = same
            .iter()
            .filter(|r| r[2] == "-")
            .map(|r| r[5].parse::<f64>().unwrap())
            .fold(0.0_f64, f64::max);
        if fields[2] == "-" {
            assert!(fields[5].parse::<f64>().unwrap() <= limit, "bound widened");
        }
    }
    let mut args: Vec<_> = numbers(fields[1]).into_iter().map(T::from_f64).collect();
    let result = fresh_call(fields[0], &args, fields[1]);
    if fields[2] != "-" {
        match result.unwrap_err() {
            Error::InvalidInput { name, .. } => {
                assert_eq!(fields[2], format!("InvalidInput:{name}"));
            }
            Error::NoValue { .. } => assert_eq!(fields[2], "NoValue"),
            other => panic!("unexpected error {other:?}"),
        }
        return;
    }
    let mut actual = result.unwrap();
    assert!(meets_bounds(fields, &actual), "O/X: {fields:?}: {actual:?}");
    actual[0] = T::from_f64(f64::NAN);
    assert!(!meets_bounds(fields, &actual));
    let position = usize::from(matches!(fields[0], "evaluate" | "refractive_index"));
    args[position] = T::from_f64(f64::NAN);
    assert!(matches!(fresh_call(fields[0], &args, fields[1]),
        Err(Error::InvalidInput { name, .. }) if !name.is_empty()));
}

#[test]
fn given_fresh_oracles_when_replayed_then_all_functions_meet_bounds_and_mutations_fail() {
    let path = std::env::var("SVERIF_FRESH_POINTS");
    let data = path.as_ref().map_or_else(
        |_| include_str!("sverif/generated/fresh_points.tsv").to_string(),
        |path| std::fs::read_to_string(path).unwrap(),
    );
    let header = data.lines().next().unwrap();
    assert!(header.contains("tools/sverif/fresh_points.py") && header.contains("mpmath "));
    assert!(data.contains("type\tfunction\targs\terror\to\tscale\tk\tx\tmono\tgroup"));
    let mut counts = std::collections::BTreeMap::new();
    let mut identities = std::collections::BTreeSet::new();
    for row in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = row.split('\t').collect();
        assert_eq!(f.len(), 10, "{row}");
        *counts.entry((f[0], f[1])).or_insert(0) += 1;
        let identity = match f[0] {
            "f32" => format!("{:?}", rounded_key::<f32>(f[2])),
            "f64" => format!("{:?}", rounded_key::<f64>(f[2])),
            _ => f[2].to_string(),
        };
        assert!(
            identities.insert((f[0], f[1], identity)),
            "duplicate: {row}"
        );
        match f[0] {
            "f64" => replay_fresh::<f64>(&f[1..]),
            "f32" => replay_fresh::<f32>(&f[1..]),
            "exact" => {
                assert!(
                    !common::exact_rows()
                        .iter()
                        .any(|r| r.function == f[1] && r.text == f[2])
                );
                assert_eq!(exact_call(f[1], f[2]), f[4]);
            }
            other => panic!("unknown fresh type {other}"),
        }
    }
    assert_eq!(counts.len(), 88); // 42 numerical functions in both types, four exact.
    assert!(
        counts
            .iter()
            .all(|((_, n), c)| *c >= 3 && (*n == "refractive_index" || *c <= 6))
    );
}

fn binding_rows<T: Float>(precision: &str) -> String {
    let hex = |v: &[T]| {
        v.iter()
            .map(|x| format!("{:016x}", x.to_f64().to_bits()))
            .collect::<Vec<_>>()
    };
    let mut output = String::new();
    for line in include_str!("sverif/generated/fresh_points.tsv").lines() {
        let f: Vec<_> = line.split('\t').collect();
        if f.first() != Some(&precision) {
            continue;
        }
        let base: Vec<_> = numbers(f[2]).into_iter().map(T::from_f64).collect();
        let at = usize::from(matches!(f[1], "evaluate" | "refractive_index"));
        let mut invalid = base.clone();
        invalid[at] = T::from_f64(f64::NAN);
        let mut pole = base.clone();
        pole[at] = T::ZERO;
        for args in [base, invalid, pole] {
            let (values, kind, name) = match fresh_call(f[1], &args, f[2]) {
                Ok(values) => (values, 0, "-"),
                Err(Error::InvalidInput { name, .. }) => (Vec::new(), 1, name),
                Err(Error::NoValue { .. }) => (Vec::new(), 2, "-"),
                Err(other) => panic!("unexpected error {other:?}"),
            };
            let (h, v) = (hex(&args).join(","), hex(&values).join(","));
            writeln!(output, "{}\t{precision}\t{h}\t{v}\t{kind}\t{name}", f[1]).unwrap();
        }
    }
    output
}

fn binding_process(program: &str, args: &[&str], input: &str, success: bool) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    // The `sh` programs run `go`, so the Go tool is the one to look for.
    let present = if program == "sh" {
        tool_present::tool_present("go", "version")
    } else {
        tool_present::tool_present(program, "--version")
    };
    if !present {
        return;
    }
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let owned = input.to_string();
    let writer = std::thread::spawn(move || stdin.write_all(owned.as_bytes()).unwrap());
    let result = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(
        result.status.success() == success,
        "{program}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
}

const NUMERIC_NODE: &str = r"
const fs = await import('node:fs');
const assert = await import('node:assert/strict');
const { load, MaterialsOpticalError } = await import('./wasm/js/materials-optical.js');
const m = await load(await WebAssembly.compile(await fs.promises.readFile('target/wasm/ricemath_materials_optical_wasm.wasm')));
const decode = h => { const b=Buffer.alloc(8); b.writeBigUInt64LE(BigInt('0x'+h)); return b.readDoubleLE(); };
const encode = v => { const b=Buffer.alloc(8); b.writeDoubleLE(v); return b.readBigUInt64LE().toString(16).padStart(16,'0'); };
let count=0;
for (const line of fs.readFileSync(0,'utf8').trim().split('\n')) {
 const [name,type,args,expected,kind,field]=line.split('\t');
 let actual='', code=0;
 try {
   m[type].call(name,args.split(',').map(decode));
   const ex=m.exports, n=ex.rm_materialsoptical_wasm_result_len(), p=ex.rm_materialsoptical_wasm_result_ptr();
   const view=new DataView(ex.memory.buffer);
   actual=Array.from({length:n},(_,i)=>encode(view.getFloat64(p+i*8,true))).join(',');
 } catch(e) { assert.ok(e instanceof MaterialsOpticalError); code=e.status%256; }
 assert.equal(code,Number(kind),name);
 assert.equal(actual,expected,name);
 count++;
}
assert.ok(count>500);
";
const NUMERIC_PYTHON: &str = r"
import concurrent.futures, importlib.util, struct, sys
import pyrmathmaterialsoptical as api
spec=importlib.util.spec_from_file_location('replay','python/tests/test_replay.py')
r=importlib.util.module_from_spec(spec); spec.loader.exec_module(r)
rows=[line.split('\t') for line in sys.stdin.read().splitlines()]
def compare(row):
    name,ty,args,expected,kind,field=row
    suffix='_f32' if ty=='f32' else ''
    values=r.arguments(name,args,suffix)
    try:
        result=getattr(api,name+suffix)(*values)
    except api.MaterialsOpticalError as e:
        assert e.status%256==int(kind), (name,e.status,kind)
        assert e.name==('' if field=='-' else field), (name,e.name,field)
        return
    assert int(kind)==0, (name,kind)
    actual=','.join(struct.pack('>d',v).hex() for v in r.flatten(name,values,result))
    assert actual==expected, (name,ty,actual,expected)
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
    list(pool.map(compare,rows))
assert len(rows)>500
";

#[test]
fn given_fresh_binding_calls_when_replayed_then_native_bits_and_mutation_guards_match() {
    if std::env::var_os("SVERIF_BINDINGS").is_none() {
        return; // The gate enables this after building the C and wasm artifacts.
    }
    let rows = binding_rows::<f64>("f64") + &binding_rows::<f32>("f32");
    assert_ne!(rows, "");
    let (first, rest) = rows.split_once('\n').unwrap();
    let mut fields: Vec<_> = first.split('\t').collect();
    assert_eq!(fields[4], "0");
    fields[3] = "7ff8000000000000";
    let mutated = fields.join("\t") + "\n" + rest;
    for (data, success) in [(&rows, true), (&mutated, false)] {
        binding_process(
            "node",
            &["--input-type=module", "-e", NUMERIC_NODE],
            data,
            success,
        );
        binding_process("python3", &["-c", NUMERIC_PYTHON], data, success);
    }
}

fn close<T: Float>(a: T, b: T, tol: f64) -> bool {
    let (a, b) = (a.to_f64(), b.to_f64());
    (a - b).abs() <= tol * a.abs().max(b.abs())
}
fn sweep<T: Float>(tol: f64) {
    use ricemath_materials_optical::{derived, optical as o};
    // Log-spaced wavelengths 0.1 to 100 um, not taken from any fixture.
    for i in 0..200 {
        let l = T::from_f64(0.1 * 10f64.powf(f64::from(i) * 3.0 / 199.0 + 0.00137));
        assert!(close(
            o::wavelength_um(photon_energy_ev(l).unwrap()).unwrap(),
            l,
            tol
        ));
        assert!(close(
            o::wavelength_from_wavenumber_um(o::wavenumber_per_cm(l).unwrap()).unwrap(),
            l,
            tol
        ));
        assert!(close(
            o::wavelength_from_frequency_um(o::frequency_thz(l).unwrap()).unwrap(),
            l,
            tol
        ));
        // Energy falls and frequency falls as wavelength grows.
        let l2 = T::from_f64(l.to_f64() * 1.01);
        assert!(photon_energy_ev(l2).unwrap().to_f64() < photon_energy_ev(l).unwrap().to_f64());
        assert!(o::frequency_thz(l2).unwrap().to_f64() < o::frequency_thz(l).unwrap().to_f64());
        let n = T::from_f64(1.0 + f64::from(i) * 0.01);
        let k = T::from_f64(f64::from(i % 17) * 0.05 + 0.01);
        let eps = o::permittivity_from_nk(n, k).unwrap();
        let back = o::nk_from_permittivity(eps).unwrap();
        assert!(close(back.re, n, tol * 10.0) && close(back.im, k, tol * 10.0));
        let alpha = o::absorption_coefficient(k, l).unwrap();
        assert!(close(
            o::extinction_coefficient(alpha, l).unwrap(),
            k,
            tol * 10.0
        ));
        // With no dispersion the group index is the index.
        assert!(close(derived::group_index(l, n, T::ZERO).unwrap(), n, tol));
    }
}

#[test]
fn given_each_d4_property_when_fresh_test_runs_then_it_passes_under_five_seconds() {
    let start = std::time::Instant::now();
    sweep::<f64>(1e-12);
    sweep::<f32>(1e-4);
    assert!(photon_energy_ev(f64::NAN).is_err());
    assert!(start.elapsed().as_secs_f64() < 5.0);
}

const GO_MAIN: &str = r#"package main

import (
	"bufio"
	"errors"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"sync"

	m "m"
)

func pairs[T m.Float](a []T) (r [][2]T) { for i := 0; i+1 < len(a); i += 2 { r = append(r, [2]T{a[i], a[i+1]}) }; return }
func triples[T m.Float](a []T) (r [][3]T) { for i := 0; i+2 < len(a); i += 3 { r = append(r, [3]T{a[i], a[i+1], a[i+2]}) }; return }
func quads[T m.Float](a []T) (r [][4]T) { for i := 0; i+3 < len(a); i += 4 { r = append(r, [4]T{a[i], a[i+1], a[i+2], a[i+3]}) }; return }

func c4[T m.Float](a []T) (c [4]T)   { copy(c[:], a[1:]); return }
func c6[T m.Float](a []T) (c [6]T)   { copy(c[:], a[1:]); return }
func c17[T m.Float](a []T) (c [17]T) { copy(c[:], a[1:]); return }

func one[T m.Float](v T, err error) ([]T, error)          { return []T{v}, err }
func three[T m.Float](v [3]T, err error) ([]T, error)     { return v[:], err }
func pair[T m.Float](z m.Complex[T], err error) ([]T, error) { return []T{z.Re, z.Im}, err }

func call[T m.Float](name string, a []T) ([]T, error) {
	switch name {
	case "cauchy": return one(m.Cauchy(a[0], a[1], pairs(a[2:])))
	case "conrady": return one(m.Conrady(a[0], a[1], a[2], a[3]))
	case "herzberger": return one(m.Herzberger(a[0], c6(a)))
	case "polynomial": return one(m.Polynomial(a[0], a[1], pairs(a[2:])))
	case "formula4": return one(m.Formula4(a[0], c17(a)))
	case "gas": return one(m.Gas(a[0], a[1], pairs(a[2:])))
	case "retro": return one(m.Retro(a[0], c4(a)))
	case "exotic": return one(m.Exotic(a[0], c6(a)))
	case "sellmeier": return one(m.Sellmeier(a[0], a[1], pairs(a[2:])))
	case "sellmeier2": return one(m.Sellmeier2(a[0], a[1], pairs(a[2:])))
	case "evaluate": return one(m.Evaluate(uint8(a[0]), a[2:], a[1]))
	case "refractive_index": return one(m.RefractiveIndex(m.NewMaterial(int(a[0])), a[1]))
	case "absorption_coefficient": return one(m.AbsorptionCoefficient(a[0], a[1]))
	case "photon_energy_ev": return one(m.PhotonEnergyEv(a[0]))
	case "wavelength_um": return one(m.WavelengthUm(a[0]))
	case "group_index": return one(m.GroupIndex(a[0], a[1], a[2]))
	case "group_velocity_dispersion": return one(m.GroupVelocityDispersion(a[0], a[1]))
	case "dispersion_parameter": return one(m.DispersionParameter(a[0], a[1]))
	case "abbe_number": return one(m.AbbeNumber(a[0], a[1], a[2]))
	case "extinction_coefficient": return one(m.ExtinctionCoefficient(a[0], a[1]))
	case "wavenumber_per_cm": return one(m.WavenumberPerCm(a[0]))
	case "wavelength_from_wavenumber_um": return one(m.WavelengthFromWavenumberUm(a[0]))
	case "frequency_thz": return one(m.FrequencyThz(a[0]))
	case "wavelength_from_frequency_um": return one(m.WavelengthFromFrequencyUm(a[0]))
	case "kk_eps1": return one(m.KkEps1(a[0], a[1], pairs(a[2:])))
	case "sellmeier_derivatives": return three(m.SellmeierDerivatives(a[0], a[1], pairs(a[2:])))
	case "cauchy_derivatives": return three(m.CauchyDerivatives(a[0], a[1], pairs(a[2:])))
	case "conrady_derivatives": return three(m.ConradyDerivatives(a[0], a[1], a[2], a[3]))
	case "herzberger_derivatives": return three(m.HerzbergerDerivatives(a[0], c6(a)))
	case "polynomial_derivatives": return three(m.PolynomialDerivatives(a[0], a[1], pairs(a[2:])))
	case "formula4_derivatives": return three(m.Formula4Derivatives(a[0], c17(a)))
	case "gas_derivatives": return three(m.GasDerivatives(a[0], a[1], pairs(a[2:])))
	case "retro_derivatives": return three(m.RetroDerivatives(a[0], c4(a)))
	case "exotic_derivatives": return three(m.ExoticDerivatives(a[0], c6(a)))
	case "drude": return pair(m.Drude(a[0], a[1], a[2], a[3]))
	case "lorentz": return pair(m.Lorentz(a[0], a[1], triples(a[2:])))
	case "drude_lorentz": return pair(m.DrudeLorentz(a[0], a[1], a[2], a[3], triples(a[4:])))
	case "brendel_bormann": return pair(m.BrendelBormann(a[0], a[1], a[2], a[3], quads(a[4:])))
	case "nk_from_permittivity": return pair(m.NkFromPermittivity(m.NewComplex(a[0], a[1])))
	case "permittivity_from_nk": return pair(m.PermittivityFromNk(a[0], a[1]))
	case "interpolate_nk": return pair(m.InterpolateNk(a[0], triples(a[1:])))
	case "tauc_lorentz": return pair(m.TaucLorentz(a[0], a[1], a[2], a[3], a[4], a[5]))
	}
	panic("unrecognized function " + name)
}

func replay[T m.Float](f []string) string {
	var a []T
	for _, h := range strings.Split(f[2], ",") {
		bits, _ := strconv.ParseUint(h, 16, 64)
		a = append(a, T(math.Float64frombits(bits)))
	}
	values, err := call(f[0], a)
	kind, field := "0", "-"
	var invalid *m.InvalidInputError
	if errors.As(err, &invalid) {
		kind, field = "1", invalid.Name
	} else if errors.Is(err, m.ErrNoValue) {
		kind = "2"
	} else if err != nil {
		panic(err)
	}
	got := []string{}
	if err == nil {
		for _, v := range values { got = append(got, fmt.Sprintf("%016x", math.Float64bits(float64(v)))) }
	}
	return strings.Join(got, ",") + "\t" + kind + "\t" + field
}

func unescape(s string) string { return strings.NewReplacer(`\\`, `\`, `\n`, "\n", `\t`, "\t", `\r`, "\r").Replace(s) }

func hexes(v []float64) string {
	out := make([]string, len(v))
	for i, x := range v { out[i] = fmt.Sprintf("%016x", math.Float64bits(x)) }
	return strings.Join(out, ",")
}

func exact(name, text string) string {
	switch name {
	case "material", "find":
		var r *m.Material
		if i, _ := strconv.Atoi(strings.Split(text, ",")[0]); name == "material" { r = m.NewMaterial(i) } else { r = m.Find(unescape(text)) }
		if r == nil { return "none" }
		return "present " + r.Name
	case "parse_formula":
		e, err := m.ParseFormula[float64](unescape(text))
		if err != nil { return "error " + err.Error() }
		return fmt.Sprintf("%d|%d|%s|%s|%s", e.Formula, e.Count, hexes(e.RangeUm[:]), hexes(e.Coefficients[:]), e.References)
	case "parse_tabulated":
		head, rest, _ := strings.Cut(text, ",")
		n, _ := strconv.Atoi(head)
		out := make([][3]float64, n)
		count, err := m.ParseTabulated(unescape(rest), out)
		if err != nil { return "error " + err.Error() }
		flat := []float64{}
		for _, r := range out[:count] { flat = append(flat, r[:]...) }
		return fmt.Sprintf("%d|%s", count, hexes(flat))
	}
	panic("unrecognized exact function " + name)
}

func check(line string) string {
	f := strings.Split(line, "\t")
	var got, want string
	switch f[1] {
	case "exact":
		got, want = exact(f[0], f[2]), f[3]
	case "f32":
		got, want = replay[float32](f), strings.Join(f[3:], "\t")
	default:
		got, want = replay[float64](f), strings.Join(f[3:], "\t")
	}
	if got != want && !(knownDiff[f[0]+" "+f[1]] && withinUlps(f[1], got, want)) { return fmt.Sprintf("mismatch %s %s: got %q want %q", f[0], f[1], got, want) }
	if got != want { mu.Lock(); seen[f[0]+" "+f[1]] = true; mu.Unlock() }
	return ""
}

// knownDiff lists the function and type pairs where the Go binding differs from
// the Rust bits by at most maxUlps (Go math, not libm). A pair is reported until
// it is bit-identical again, then it must leave this list.
var knownDiff = map[string]bool{
	"brendel_bormann f64": true, "cauchy_derivatives f64": true,
	"conrady_derivatives f64": true, "conrady_derivatives f32": true,
	"polynomial_derivatives f64": true, "kk_eps1 f32": true, "refractive_index f32": true,
}

const maxUlps = 4

var (
	mu   sync.Mutex
	seen = map[string]bool{}
)

func ulps(ty string, a, b uint64) uint64 {
	x, y := math.Float64frombits(a), math.Float64frombits(b)
	if math.Signbit(x) != math.Signbit(y) || math.IsNaN(x) || math.IsNaN(y) { return math.MaxUint64 }
	if ty == "f32" {
		p, q := math.Float32bits(float32(x)), math.Float32bits(float32(y))
		return uint64(max(p, q) - min(p, q))
	}
	return max(a, b) - min(a, b)
}

// withinUlps keeps the error kind and field and allows each value maxUlps apart.
func withinUlps(ty, got, want string) bool {
	g, w := strings.Split(got, "\t"), strings.Split(want, "\t")
	if g[1] != w[1] || g[2] != w[2] { return false }
	gv, wv := strings.Split(g[0], ","), strings.Split(w[0], ",")
	if len(gv) != len(wv) { return false }
	for i := range gv {
		a, _ := strconv.ParseUint(gv[i], 16, 64)
		b, _ := strconv.ParseUint(wv[i], 16, 64)
		if ulps(ty, a, b) > maxUlps { return false }
	}
	return true
}

func main() {
	var lines []string
	s := bufio.NewScanner(os.Stdin)
	s.Buffer(make([]byte, 1<<20), 1<<24)
	for s.Scan() { lines = append(lines, s.Text()) }
	// Two runs over four goroutines: every row must give the same bits each time.
	var wg sync.WaitGroup
	bad := make([][]string, 8)
	for w := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := w % 4; i < len(lines); i += 4 {
				if msg := check(lines[i]); msg != "" { bad[w] = append(bad[w], msg) }
			}
		}()
	}
	wg.Wait()
	failed := false
	for _, msgs := range bad {
		for _, msg := range msgs { fmt.Fprintln(os.Stderr, msg); failed = true }
	}
	for _, line := range lines {
		f := strings.Split(line, "\t")
		if key := f[0] + " " + f[1]; knownDiff[key] && !seen[key] {
			fmt.Fprintln(os.Stderr, "known difference is gone, remove it:", key)
			seen[key] = true
			failed = true
		}
	}
	if failed || len(lines) < 6 { os.Exit(1) }
}
"#;

const WORKER_NODE: &str = r"
const fs = await import('node:fs');
const { Worker, isMainThread, workerData } = await import('node:worker_threads');
const lines = fs.readFileSync(0,'utf8').trim().split('\n');
const script = `
import { workerData, parentPort } from 'node:worker_threads';
import fs from 'node:fs';
const { load } = await import(workerData.js);
const m = await load(await WebAssembly.compile(fs.readFileSync(workerData.wasm)));
const decode = h => { const b=Buffer.alloc(8); b.writeBigUInt64LE(BigInt('0x'+h)); return b.readDoubleLE(); };
const encode = v => { const b=Buffer.alloc(8); b.writeDoubleLE(v); return b.readBigUInt64LE().toString(16).padStart(16,'0'); };
let bad = 0;
for (const line of workerData.lines) {
  const [name,type,args,expected,kind]=line.split('\t');
  let actual='', code=0;
  try {
    m[type].call(name,args.split(',').map(decode));
    const ex=m.exports, n=ex.rm_materialsoptical_wasm_result_len(), p=ex.rm_materialsoptical_wasm_result_ptr();
    const view=new DataView(ex.memory.buffer);
    actual=Array.from({length:n},(_,i)=>encode(view.getFloat64(p+i*8,true))).join(',');
  } catch(e) { code=e.status%256; }
  if (code!==Number(kind) || actual!==expected) bad++;
}
parentPort.postMessage(bad);`;
const js = new URL('./wasm/js/materials-optical.js', 'file://' + process.cwd() + '/').href;
const results = await Promise.all([0,1,2,3].map(() => new Promise((res, rej) => {
  const w = new Worker(new URL('data:text/javascript,' + encodeURIComponent(script)), { workerData: { lines, js, wasm: 'target/wasm/ricemath_materials_optical_wasm.wasm' } });
  w.on('message', res); w.on('error', rej);
})));
if (results.some(x => x !== 0) || lines.length < 6) process.exit(1);
";

/// Serializes Go replays: parallel tests share `target/sverif_go` and its `go.mod`.
static GO_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Writes a temporary Go module in target/ that replaces the Go binding module by path.
fn go_replay(input: &str, success: bool) {
    let _guard = GO_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/sverif_go");
    std::fs::create_dir_all(&dir).unwrap();
    let root = env!("CARGO_MANIFEST_DIR");
    std::fs::write(
        dir.join("go.mod"),
        format!("module sverifgo\n\ngo 1.24\n\nrequire m v0.0.0\n\nreplace m => {root}/go\n"),
    )
    .unwrap();
    std::fs::write(dir.join("main.go"), GO_MAIN).unwrap();
    let go_dir = dir.to_str().unwrap();
    binding_process(
        "sh",
        &["-c", &format!("cd {go_dir} && GOFLAGS=-mod=mod go run .")],
        input,
        success,
    );
}

/// The first value row of `rows` with its expected bits changed to a quiet NaN.
fn mutate_first_value(rows: &str) -> String {
    let mut lines: Vec<String> = rows.lines().map(str::to_string).collect();
    let at = lines
        .iter()
        .position(|l| l.split('\t').nth(4) == Some("0"))
        .unwrap();
    let mut fields: Vec<&str> = lines[at].split('\t').collect();
    fields[3] = "7ff8000000000000";
    lines[at] = fields.join("\t");
    lines.join("\n") + "\n"
}

#[test]
fn given_fresh_binding_calls_through_go_when_all_functions_replay_then_bits_or_known_ulps_hold() {
    if std::env::var_os("SVERIF_BINDINGS").is_none() {
        return; // The gate enables this after building the wasm artifact.
    }
    let rows = binding_rows::<f64>("f64") + &binding_rows::<f32>("f32");
    let names: std::collections::BTreeSet<_> = rows
        .lines()
        .map(|l| {
            let f: Vec<_> = l.split('\t').collect();
            (f[0], f[1])
        })
        .collect();
    assert_eq!(names.len(), 84, "42 numerical functions in f64 and f32");
    let mutated = mutate_first_value(&rows);
    assert_ne!(mutated, rows);
    // Go runs every row twice over four goroutines: same bits on both runs.
    go_replay(&rows, true);
    go_replay(&mutated, false);
    // Wasm: four worker threads each load a fresh module and replay every row.
    binding_process(
        "node",
        &["--input-type=module", "-e", WORKER_NODE],
        &rows,
        true,
    );
    binding_process(
        "node",
        &["--input-type=module", "-e", WORKER_NODE],
        &mutated,
        false,
    );
}

/// The fresh exact-text rows: function, `exact`, escaped text, native output.
fn exact_binding_rows() -> String {
    let mut output = String::new();
    for line in include_str!("sverif/generated/fresh_points.tsv").lines() {
        let f: Vec<_> = line.split('\t').collect();
        if f.first() == Some(&"exact") {
            let native = exact_call(f[1], f[2]);
            writeln!(output, "{}\texact\t{}\t{native}", f[1], f[2]).unwrap();
        }
    }
    output
}

const PY_COMMON: &str = r"
import re, struct, sys
def unescape(s):
    return re.sub(r'\\(.)', lambda m: {'n': '\n', 't': '\t', 'r': '\r', '\\': '\\'}[m.group(1)], s)
def hexes(v):
    return ','.join(struct.pack('>d', x).hex() for x in v)
def replay(run):
    rows = [line.split('\t') for line in sys.stdin.read().splitlines()]
    for name, _, text, expected in rows:
        actual = run(name, text)
        assert actual == expected, (name, actual, expected)
    assert len(rows) >= 12
";

const EXACT_C: &str = r"
import ctypes, os
c = ctypes
lib = c.CDLL(os.environ['RICEMATH_MATERIALS_OPTICAL_LIB'])
P8 = c.POINTER(c.c_uint8)
class Detail(c.Structure):
    _fields_ = [('code', c.c_int32), ('set', c.c_uint32), ('expected', c.c_uint64), ('found', c.c_uint64), ('index', c.c_uint64), ('ev', c.c_double), ('fv', c.c_double), ('field', c.c_char * 32), ('reason', c.c_char * 128)]
class Entry(c.Structure):
    _fields_ = [('formula', c.c_uint8), ('range_um', c.c_double * 2), ('coefficients', c.c_double * 17), ('count', c.c_size_t), ('references', P8), ('references_len', c.c_size_t)]
class Material(c.Structure):
    _fields_ = [('name', P8), ('name_len', c.c_size_t), ('formula', c.c_uint8), ('coefficients', c.POINTER(c.c_double)), ('coefficients_len', c.c_size_t), ('range_um', c.c_double * 2), ('references', P8), ('references_len', c.c_size_t)]
class Optional(c.Structure):
    _fields_ = [('value', Material), ('present', c.c_int32)]
def run(name, text):
    d = Detail()
    if name in ('material', 'find'):
        o = Optional()
        if name == 'material':
            status = lib.rm_materialsoptical_material(c.c_size_t(int(text.split(',')[0])), c.byref(o), c.byref(d))
        else:
            b = unescape(text).encode()
            status = lib.rm_materialsoptical_find(b, c.c_size_t(len(b)), c.byref(o), c.byref(d))
        assert status == 0, status
        return c.string_at(o.value.name, o.value.name_len).decode() if o.present else 'none'
    if name == 'parse_formula':
        b = unescape(text).encode()
        e = Entry()
        status = lib.rm_materialsoptical_parse_formula(b, c.c_size_t(len(b)), c.byref(e), c.byref(d))
        assert status == 0, status
        refs = c.string_at(e.references, e.references_len).decode()
        return f'{e.formula}|{e.count}|{hexes(e.range_um)}|{hexes(e.coefficients)}|{refs}'
    cap, rest = text.split(',', 1)
    b = unescape(rest).encode()
    out = ((c.c_double * 3) * int(cap))()
    written = c.c_size_t()
    status = lib.rm_materialsoptical_parse_tabulated(b, c.c_size_t(len(b)), out, c.c_size_t(int(cap)), c.byref(written), c.byref(d))
    assert status == 0, status
    return f'{written.value}|' + hexes([v for row in out[:written.value] for v in row])
replay(run)
";

const EXACT_PYTHON: &str = r"
import pyrmathmaterialsoptical as api
def run(name, text):
    if name == 'material':
        r = api.material(int(text.split(',')[0]))
        return 'none' if r is None else r.name
    if name == 'find':
        r = api.find(unescape(text))
        return 'none' if r is None else r.name
    if name == 'parse_formula':
        e = api.parse_formula(unescape(text))
        coefficients = list(e.coefficients) + [0.0] * (17 - len(e.coefficients))
        return f'{e.formula}|{e.count}|{hexes(e.range_um)}|{hexes(coefficients)}|{e.references}'
    cap, rest = text.split(',', 1)
    out = [(0.0, 0.0, 0.0)] * int(cap)
    count = api.parse_tabulated(unescape(rest), out)
    return f'{count}|' + hexes([v for row in out[:count] for v in row])
replay(run)
";

const EXACT_NODE: &str = r"
const fs = await import('node:fs');
const assert = await import('node:assert/strict');
const { load } = await import('./wasm/js/materials-optical.js');
const m = await load(await WebAssembly.compile(await fs.promises.readFile('target/wasm/ricemath_materials_optical_wasm.wasm')));
const unescape = s => s.replace(/\\(.)/g, (_, c) => ({ n: '\n', t: '\t', r: '\r', '\\': '\\' })[c]);
const encode = v => { const b=Buffer.alloc(8); b.writeDoubleLE(v); return b.readBigUInt64LE().toString(16).padStart(16,'0'); };
const raw = () => { const ex=m.exports, n=ex.rm_materialsoptical_wasm_result_len(), p=ex.rm_materialsoptical_wasm_result_ptr(); return Array.from(new Float64Array(ex.memory.buffer, p, n)); };
const rows = fs.readFileSync(0,'utf8').trim().split('\n').map(l => l.split('\t'));
for (const [name, , text, expected] of rows) {
  let actual;
  if (name === 'material' || name === 'find') {
    const r = name === 'material' ? m.f64.material(Number(text.split(',')[0])) : m.f64.find(unescape(text));
    actual = r === null ? 'none' : r.name;
  } else if (name === 'parse_formula') {
    const e = m.f64.parseFormula(unescape(text));
    const r = raw();
    actual = `${e.formula}|${e.count}|${r.slice(1,3).map(encode).join(',')}|${r.slice(3,20).map(encode).join(',')}|${e.reference}`;
  } else {
    const comma = text.indexOf(',');
    const t = m.f64.parseTabulated(Number(text.slice(0, comma)), unescape(text.slice(comma + 1)));
    actual = `${t.count}|` + t.rows.flatMap(r => [r.lambda, r.n, r.k]).map(encode).join(',');
  }
  assert.equal(actual, expected, name);
}
assert.ok(rows.length >= 12);
";

#[test]
fn given_fresh_binding_calls_of_exact_text_when_replayed_then_all_bindings_match() {
    if std::env::var_os("SVERIF_BINDINGS").is_none() {
        return; // The gate enables this after building the C and wasm artifacts.
    }
    let rows = exact_binding_rows();
    let functions: std::collections::BTreeSet<_> = rows
        .lines()
        .map(|l| l.split('\t').next().unwrap())
        .collect();
    assert_eq!(
        functions.into_iter().collect::<Vec<_>>(),
        ["find", "material", "parse_formula", "parse_tabulated"]
    );
    let (first, rest) = rows.split_once('\n').unwrap();
    let mutated = format!("{first}x\n{rest}");
    for (data, success) in [(&rows, true), (&mutated, false)] {
        for script in [EXACT_C, EXACT_PYTHON] {
            let code = format!("{PY_COMMON}{script}");
            binding_process("python3", &["-c", &code], data, success);
        }
        binding_process(
            "node",
            &["--input-type=module", "-e", EXACT_NODE],
            data,
            success,
        );
        go_replay(data, success);
    }
}

include!("sverif/boundary_cases.rs");

// F3 audit: documentation claims (D6) and test expectations (D7), read from the repository files.
fn repository_audit_available() -> bool {
    if std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/sverif")
        .is_dir()
    {
        true
    } else {
        println!("SKIPPED: docs/sverif folder absent from packaged crate");
        false
    }
}

fn repo_text(path: &str) -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let (stem, ext) = path.rsplit_once('.').unwrap_or((path, ""));
    if root.join(format!("{stem}.d/_frame.{ext}")).is_file() {
        let mut paths = repo_files(&format!("{stem}.d"), &format!(".{ext}"));
        let frame = format!("{stem}.d/_frame.{ext}");
        paths.retain(|p| p != &frame);
        paths.insert(0, frame);
        return paths
            .iter()
            .map(|p| repo_text(p))
            .collect::<Vec<_>>()
            .join("\n");
    }
    std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn repo_files(dir: &str, ext: &str) -> Vec<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
    let entries = std::fs::read_dir(root).into_iter().flatten().flatten();
    let names = entries.map(|e| format!("{dir}/{}", e.file_name().to_string_lossy()));
    let mut names: Vec<String> = names.filter(|n| n.ends_with(ext)).collect();
    names.sort();
    names
}

fn has(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| text.contains(n))
}

fn specs() -> Vec<(String, String)> {
    let paths = repo_files("spec", ".yaml").into_iter();
    paths.map(|p| (p.clone(), repo_text(&p))).collect()
}

fn field<'a>(text: &'a str, key: &str) -> &'a str {
    let value = text.lines().find_map(|l| l.strip_prefix(key));
    value.map_or("", |v| v.trim().trim_matches('"'))
}

fn list<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    let items = field(text, key).trim_matches(['[', ']']).split(',');
    items.map(str::trim).filter(|s| !s.is_empty()).collect()
}

fn section<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    let below = text.lines().skip_while(|l| !l.starts_with(key));
    let body = below.skip(1).take_while(|l| l.starts_with(' '));
    body.map(str::trim).collect()
}

fn scan(files: &[String], hit: impl Fn(&str) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    for file in files {
        for (i, line) in repo_text(file).lines().enumerate() {
            let t = line.trim();
            if !t.starts_with("//") && hit(t) {
                out.push(format!("{file}:{}: {t}", i + 1));
            }
        }
    }
    out
}

fn defines(line: &str, prefix: &str, name: &str) -> bool {
    let rest = line.strip_prefix(prefix).and_then(|r| r.strip_prefix(name));
    rest.is_some_and(|r| r.starts_with(['<', '(']))
}

fn fn_doc(module: &str, name: &str) -> Option<String> {
    let text = repo_text(&format!("src/{module}.rs"));
    let lines: Vec<&str> = text.lines().map(str::trim_start).collect();
    let at = lines.iter().position(|l| defines(l, "pub fn ", name))?;
    let above = lines[..at].iter().rev();
    let block = above.take_while(|l| l.starts_with("///") || l.starts_with("#["));
    let mut doc: Vec<&str> = block.filter_map(|l| l.strip_prefix("///")).collect();
    doc.reverse();
    Some(doc.join("\n"))
}

fn signature_args(signature: &str) -> Vec<&str> {
    let rest = signature.split_once('(').map_or("", |(_, r)| r);
    let inner = rest.rsplit_once(") ->").or_else(|| rest.rsplit_once(')'));
    let pairs = inner.map_or("", |(a, _)| a).split(',');
    let names = pairs.filter_map(|a| a.split_once(": ").map(|(n, _)| n.trim()));
    let ident = |n: &&str| n.chars().all(|c| c.is_alphanumeric() || c == '_');
    names.filter(|n| !n.is_empty()).filter(ident).collect()
}

/// D6.1: differences between the errors and bounds of each spec and the doc of its functions.
fn doc_spec_differences() -> Vec<String> {
    let mut out = Vec::new();
    for (path, text) in specs() {
        let (module, note) = (field(&text, "module:"), field(&text, "range_note:"));
        let joined = section(&text, "signatures:").join(" ");
        let names_no_value = has(&note.to_lowercase(), &["novalue", "nonfinite"]);
        for name in list(&text, "functions:") {
            let own = fn_doc(module, name).unwrap_or_default();
            // A derivative doc delegates its rules and errors to its base function by link.
            let link = own.split("errors of [`").nth(1);
            let base = link.and_then(|r| r.split_once('`'));
            let doc = match base.and_then(|(b, _)| fn_doc(module, b)) {
                Some(base_doc) => format!("{own}\n{base_doc}"),
                None => own,
            };
            let Some(signature) = joined.split("pub fn ").find(|s| defines(s, "", name)) else {
                out.push(format!("{path}: no signature for {name}"));
                continue;
            };
            let fallible = signature.contains("Result<");
            let (inv, nov) = (doc.contains("InvalidInput"), doc.contains("NoValue"));
            let checks = [
                (fallible != doc.contains("# Errors"), "Result vs # Errors"),
                (fallible && !inv, "lacks InvalidInput"),
                (fallible && names_no_value && !nov, "lacks NoValue"),
            ];
            let failed = checks.iter().filter(|c| c.0);
            let mut gaps: Vec<String> = failed.map(|c| c.1.to_owned()).collect();
            for variant in doc.split("Error::").skip(1) {
                let v = variant.split(|c: char| !c.is_ascii_alphanumeric()).next();
                if !matches!(v, Some("InvalidInput" | "NoValue")) {
                    gaps.push(format!("unknown Error::{v:?}"));
                }
            }
            for arg in signature_args(signature) {
                if fallible && !doc.contains(arg) && !note.contains(arg) {
                    gaps.push(format!("argument {arg} has no bound"));
                }
            }
            out.extend(gaps.iter().map(|g| format!("{path}: {name} {g}")));
        }
    }
    out
}

/// D6.3: the number-type rule (D45) in the doc of one function per class.
fn number_type_rule_gaps() -> Vec<String> {
    let mut out = Vec::new();
    let rule = ["f32", "f64", "caller"];
    let classes = "sellmeier.sellmeier tabulated.interpolate_nk optical.photon_energy_ev";
    for class in classes.split(' ').chain(["materials.refractive_index"]) {
        let (module, name) = class.split_once('.').unwrap();
        let doc = fn_doc(module, name).unwrap_or_default();
        if !rule.iter().all(|word| doc.contains(word)) {
            out.push(format!("src/{module}.rs: {name} has no type rule"));
        }
    }
    let commented = |l: &str| l.starts_with("//") && rule.iter().all(|word| l.contains(word));
    if !repo_text("src/complex.rs").lines().any(commented) {
        out.push("src/complex.rs: Complex has no type rule".to_owned());
    }
    out
}

/// D6.6: spec citations against the module doc and PROVENANCE.md, and the `read: none` locator rule.
fn citation_gaps() -> Vec<String> {
    let provenance = repo_text("PROVENANCE.md");
    let mut out = Vec::new();
    for (path, text) in specs() {
        let module = field(&text, "module:");
        let source_text = repo_text(&format!("src/{module}.rs"));
        let lines = section(&text, "citations:");
        for (i, line) in lines.iter().enumerate() {
            let Some(source) = line.strip_prefix("- source:") else {
                continue;
            };
            let source = source.trim().trim_matches('"');
            let at = |k: usize| lines.get(i + k).unwrap_or(&"").replace('"', "");
            let (locator, read) = (at(1), at(2));
            if read == "read: none" && locator != "locator: missing" {
                out.push(format!("{path}: {locator} with {read}"));
            }
            // The key is the first word of five or more letters: an author, a database or a term.
            let words = source.split(|c: char| !c.is_alphanumeric() && c != '.' && c != '-');
            let mut words = words.map(|w| w.trim_end_matches('.'));
            let five = |w: &&str| w.chars().filter(char::is_ascii_alphabetic).count() >= 5;
            let key = words.find(five).unwrap_or(source);
            for (file, text) in [(module, &source_text), ("PROVENANCE.md", &provenance)] {
                out.extend((!text.contains(key)).then(|| format!("{path}: {key:?} not in {file}")));
            }
        }
    }
    out
}

/// D6.7: PLAN.md accuracy table, README and CHANGELOG against docs/validation-report.json.
fn accuracy_table_gaps() -> Vec<String> {
    let plan = repo_text("PLAN.md");
    let lists = ["README.md", "CHANGELOG.md"].map(|f| (f, repo_text(f)));
    let mut out = Vec::new();
    let report = repo_text("docs/validation-report.json");
    for line in report.lines().filter(|l| l.contains("\"function\":")) {
        let get = |key: &str| {
            let rest = line.split(&format!("\"{key}\":")).nth(1).unwrap_or("");
            let value = rest.split([',', '}']).next().unwrap_or("");
            value.trim_matches('"').to_owned()
        };
        let (name, ty, worst) = (get("function"), get("type"), get("worst"));
        let column = ["f64", "f32"].iter().position(|t| *t == ty).map(|p| p + 2);
        let numeric = |v: &str| v.parse::<f64>().ok();
        let cell = |r: &str, c: usize| r.split('|').nth(c).map(str::trim).and_then(numeric);
        let scalar = name.strip_suffix("_batch").unwrap_or(&name);
        let row = format!("| `{scalar}` |");
        let mut rows = plan.lines().filter(|l| l.starts_with(&row));
        if column.is_some_and(|c| !rows.any(|r| cell(r, c) == numeric(&worst))) {
            out.push(format!("PLAN.md: {name} {ty} is not {worst}"));
        }
        let names = [format!("`{name}`"), format!("{name}(")];
        for (file, text) in &lists {
            if !names.iter().any(|n| text.contains(n)) {
                out.push(format!("{file}: {name} not listed"));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// D7.2: an `expected`, `want` or `reference` binding that calls a public function of the crate.
/// The one allowed case is the D45 cross-type check in this file: its f64 reference is itself
/// replayed against the independent fixtures (route O) in tests/materials.rs.
fn expected_from_crate() -> Vec<String> {
    let specs = specs();
    let functions = specs.iter().flat_map(|(_, t)| list(t, "functions:"));
    let functions: Vec<&str> = functions.collect();
    let mut out = Vec::new();
    for file in repo_files("tests", ".rs") {
        let text = repo_text(&file);
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        for (i, t) in lines.iter().enumerate() {
            let starts = ["let expected", "let want", "let reference"];
            if !starts.iter().any(|p| t.starts_with(p)) {
                continue;
            }
            let next = lines.get(i + 1).filter(|_| !t.ends_with(';'));
            let binding = format!("{t} {}", next.unwrap_or(&""));
            let rhs = binding.split_once('=').map_or("", |(_, r)| r);
            for f in &functions {
                let calls = has(rhs, &[&format!("{f}("), &format!("{f}::<")]);
                if calls && !(file == "tests/sverif.rs" && *f == "refractive_index") {
                    out.push(format!("{file}:{}: expected value from {f}", i + 1));
                }
            }
        }
    }
    out
}

/// D7.3: tolerances wider than a spec allows (a relative 1e-6 or wider literal tolerance).
/// A finite-difference check carries truncation error; it is route P, not a fixture bound.
fn wide_tolerances() -> Vec<String> {
    scan(&repo_files("tests", ".rs"), |t| {
        let wide = has(t, &["1e-6", "1e-5", "1e-4", "1e-3", "1e-2"]);
        let difference = has(t, &["(plus - ", "+ minus)"]);
        wide && !difference && has(t, &["abs()", "tol"])
    })
}

/// D7.4: `#[ignore]` without a reason, `#[allow(` or `noqa` in sources and tests.
fn lint_switch_offs() -> Vec<String> {
    let mut files = Vec::new();
    for dir in "src tests capi/src wasm/src tools/lint tools/oracle".split(' ') {
        files.extend(repo_files(dir, ".rs"));
        files.extend(repo_files(dir, ".py"));
    }
    scan(&files, |t| {
        let ignore = t.starts_with("#[ignore") && !t.contains("= \"");
        let allow = t.starts_with("#[allow(") || t.starts_with("#![allow(");
        let noqa = t.contains(concat!("# no", "qa"));
        !has(t, &["\"#[", "'#["]) && (ignore || allow || noqa)
    })
}

/// D7.7: each spec lists f32 and f64, and its test files use both types.
fn type_coverage_gaps() -> Vec<String> {
    let mut out = Vec::new();
    for (path, text) in specs() {
        let types = field(&text, "types:");
        if !(types.contains("f32") && types.contains("f64")) {
            out.push(format!("{path}: types {types}"));
        }
        let tests = text.lines().filter_map(|l| l.trim().strip_prefix("test:"));
        let mut tests: Vec<&str> = tests.map(str::trim).collect();
        tests.dedup();
        for test in tests {
            let text = repo_text(test);
            if !(text.contains("f32") && text.contains("f64")) {
                out.push(format!("{test}: not both f32 and f64"));
            }
            // Fixture error rows replayed by tests/common name the argument of each InvalidInput.
            if !has(&text, &["InvalidInput", "common::"]) {
                out.push(format!("{test}: no InvalidInput case"));
            }
        }
    }
    out
}

/// D7.8: the hard cases of PLAN.md named in the fixture notes of each family that has them.
fn hard_case_gaps() -> Vec<String> {
    let mut out = Vec::new();
    for (family, needles) in [
        ("sellmeier", "2^-30|2^-20|2^-10|at a resonance"),
        ("oscillator", "2^-30|2^-20|resonance"),
        ("optical", "n near k"),
        ("tabulated", "2^-40"),
    ] {
        let text = repo_text(&format!("spec/{family}.yaml"));
        let note = field(&text, "range_note:");
        for needle in needles.split('|').filter(|n| !note.contains(n)) {
            out.push(format!("spec/{family}.yaml: range_note lacks {needle}"));
        }
    }
    out
}

/// D7.5: the replay guard and each binding replay feed a broken value and expect a failure.
fn guard_gaps() -> Vec<String> {
    let mut out = Vec::new();
    let guard = repo_text("tests/replay_guard.rs");
    if !has(&guard, &["#[should_panic", "is_err()", "catch_unwind"]) {
        out.push("tests/replay_guard.rs: no broken-value check".to_owned());
    }
    let own = repo_text("tests/sverif.rs");
    for marker in ["(&mutated, false)", "&mutated,\n        false"] {
        if !own.contains(marker) {
            out.push(format!("tests/sverif.rs: no replay {marker:?}"));
        }
    }
    out
}

#[test]
fn given_each_public_function_doc_when_compared_with_its_spec_then_no_difference() {
    let differences = doc_spec_differences();
    assert!(differences.is_empty(), "{differences:#?}");
}

#[test]
fn given_each_test_file_when_expected_values_traced_then_none_comes_from_the_code_under_test() {
    let found = expected_from_crate();
    assert!(found.is_empty(), "{found:#?}");
    let report = repo_text("docs/sverif/report.md");
    let harness = "tests/sverif.rs tests/fixtures.rs tests/replay_guard.rs";
    let mut recorded = Vec::new();
    for kind in ["fixture", "literal", "property", "harness"] {
        let prefix = format!("| {kind} | ");
        let row = report.lines().find(|l| l.starts_with(&prefix));
        let fields: Vec<&str> = row.unwrap_or("").split('|').map(str::trim).collect();
        assert_eq!(fields.get(3), Some(&"none from the crate"), "{kind}");
        for file in fields[2].split(", ") {
            let common = repo_text(file).contains("common::");
            let fixture = common && !harness.split(' ').any(|h| h == file);
            assert_eq!(kind == "fixture", fixture, "{file}");
            recorded.push(file.to_owned());
        }
    }
    recorded.sort();
    // Compatibility snapshots intentionally capture existing crate bits, rather than
    // supply an independent numerical oracle. Their own tests check capture coverage
    // and reject changed/missing values; keep that one file outside the oracle report.
    let independent_tests: Vec<_> = repo_files("tests", ".rs")
        .into_iter()
        .filter(|file| {
            file != "tests/plain_api_unchanged.rs"
                && file != "tests/wheel_licences.rs"
                && file != "tests/workflow_programs.rs"
        })
        .collect();
    assert_eq!(
        recorded, independent_tests,
        "one record per independent test file"
    );
}

type Check = fn() -> Vec<String>;
const AUDITS: [(&str, Check); 10] = [
    ("D6.1", doc_spec_differences),
    ("D6.3", number_type_rule_gaps),
    ("D6.6", citation_gaps),
    ("D6.7", accuracy_table_gaps),
    ("D7.2", expected_from_crate),
    ("D7.3", wide_tolerances),
    ("D7.4", lint_switch_offs),
    ("D7.5", guard_gaps),
    ("D7.7", type_coverage_gaps),
    ("D7.8", hard_case_gaps),
];
/// The f64 rows of the generated fresh-point file for `function` with no error:
/// the arguments and the route X value.
fn fresh_f64_rows(function: &str) -> Vec<(Vec<f64>, Vec<f64>)> {
    include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|f| f.len() > 7 && f[0] == "f64" && f[1] == function && f[3] == "-")
        .map(|f| (numbers(f[2]), numbers(f[7])))
        .collect()
}

/// Log-spaced wavelengths from `lo` to `hi` (both inside), `count` points.
fn log_band(lo: f64, hi: f64, count: u32) -> Vec<f64> {
    (0..count)
        .map(|i| lo * (hi / lo).powf(f64::from(i) / f64::from(count - 1)))
        .map(|l| l.clamp(lo, hi))
        .collect()
}

/// Strictly falling in f64; in f32 never rising (air changes less than one f32 step) and
/// falling from the first to the last point.
fn assert_falls<T: Float>(label: &str, band: &[f64], n: impl Fn(T) -> T) {
    let values: Vec<f64> = band.iter().map(|&l| n(T::from_f64(l)).to_f64()).collect();
    let strict = T::EPSILON.to_f64() < 1e-10;
    assert!(values[values.len() - 1] < values[0], "{label}");
    for (i, pair) in values.windows(2).enumerate() {
        assert!(
            pair[1] < pair[0] || (!strict && pair[1] <= pair[0]),
            "{label}: n({}) = {} is not below n({}) = {}",
            band[i + 1],
            pair[1],
            band[i],
            pair[0]
        );
    }
}

#[test]
fn given_sellmeier_cauchy_herzberger_records_when_swept_then_n_falls_d4_1() {
    use ricemath_materials_optical as o;
    // The 13 records (formulas 1, 2 and 6) over their bands, away from resonance.
    for record in &MATERIALS {
        let band = log_band(record.range_um[0], record.range_um[1], 400);
        assert_falls::<f64>(record.name, &band, |l| refractive_index(record, l).unwrap());
        let band32 = log_band(record.range_um[0] * 1.001, record.range_um[1] * 0.999, 40);
        assert_falls::<f32>(record.name, &band32, |l| {
            refractive_index(record, l).unwrap()
        });
    }
    // The generated sellmeier, sellmeier2, cauchy and herzberger coefficient sets, swept from
    // their first valid fresh wavelength to 4 um (below every resonance of these sets).
    for name in ["sellmeier", "sellmeier2", "cauchy", "herzberger"] {
        let rows = fresh_f64_rows(name);
        assert!(!rows.is_empty(), "{name}");
        // The first generated row is the ordinary point; later rows probe a pole.
        let band = log_band(rows[0].0[0], 4.0, 400);
        for (args, _) in rows.iter().take(1) {
            assert_falls::<f64>(name, &band, |l| {
                let mut a = args.clone();
                a[0] = l;
                fresh_call(name, &a, "").unwrap()[0]
            });
        }
    }
    // Monotone outside the band edges is not claimed; one cross-check for the direct API.
    let silica = &MATERIALS[0];
    let a = silica.coefficients[0];
    let terms = common::rows_of::<f64, 2>(&silica.coefficients[1..]);
    assert!(o::sellmeier(0.5, a, &terms).unwrap() > o::sellmeier(1.5, a, &terms).unwrap());
}

#[test]
fn given_log_spaced_wavelengths_when_energy_times_wavelength_then_equals_hc_over_e_d4_6() {
    // hc/e from route X (scipy.constants) of the generated file: x * lambda of each row.
    let rows = fresh_f64_rows("photon_energy_ev");
    assert!(rows.len() >= 3);
    let products: Vec<f64> = rows.iter().map(|(a, x)| a[0] * x[0]).collect();
    let hc_e = products[0];
    for &p in &products {
        assert!(
            (p - hc_e).abs() <= 4.0 * f64::EPSILON * hc_e,
            "{p} vs {hc_e}"
        );
    }
    // The physical value is about 1.2398 eV um.
    assert!((1.2398..1.2399).contains(&hc_e));
    for l in log_band(1e-3, 1e4, 500) {
        let product = photon_energy_ev(l).unwrap() * l;
        assert!(
            (product - hc_e).abs() <= 4.0 * f64::EPSILON * hc_e,
            "f64 at {l}: {product}"
        );
        let l32 = <f32 as Float>::from_f64(l);
        let product32 = f64::from(photon_energy_ev(l32).unwrap()) * f64::from(l32);
        assert!(
            (product32 - hc_e).abs() <= 4.0 * f64::from(f32::EPSILON) * hc_e,
            "f32 at {l32}: {product32}"
        );
    }
}

#[test]
fn given_sellmeier_records_when_lambda_goes_to_limits_then_n_tends_to_sum_d4_10() {
    use ricemath_materials_optical::sellmeier;
    let mut sets: Vec<Vec<f64>> = MATERIALS
        .iter()
        .filter(|r| r.formula == 1)
        .map(|r| r.coefficients.to_vec())
        .collect();
    sets.extend(
        fresh_f64_rows("sellmeier")
            .into_iter()
            .map(|(a, _)| a[1..].to_vec()),
    );
    assert!(sets.len() > 10);
    for c in &sets {
        let a = c[0];
        let terms = common::rows_of::<f64, 2>(&c[1..]);
        let sum_b: f64 = terms.iter().map(|t| t[0]).sum();
        // A term with c = 0 keeps b at every wavelength.
        let zero_c: f64 = terms.iter().filter(|t| t[1] == 0.0).map(|t| t[0]).sum();
        let far = (1.0 + a + sum_b).sqrt();
        let near = (1.0 + a + zero_c).sqrt();
        for (l, limit) in [(1e9, far), (1e11, far), (1e-6, near), (1e-8, near)] {
            let n = sellmeier(l, a, &terms).unwrap();
            assert!(
                (n - limit).abs() <= 1e-9 * limit,
                "{c:?} at {l}: {n} vs {limit}"
            );
        }
        // f32 tends to the same limits.
        let terms32: Vec<[f32; 2]> = terms
            .iter()
            .map(|t| t.map(<f32 as Float>::from_f64))
            .collect();
        let n32 = sellmeier(1e9_f32, <f32 as Float>::from_f64(a), &terms32).unwrap();
        // Coefficient conversion, summation and square root each round in f32.
        // Budget four roundings per term plus the background and square root.
        let operations = 4.0 * f64::from(u32::try_from(terms.len()).unwrap()) + 4.0;
        let bound = operations * f64::from(f32::EPSILON) * far;
        assert!((f64::from(n32) - far).abs() <= bound);
    }
}

fn central_difference_check<T: Float>(name: &str, args: &[f64], d1_tol: f64, d2_tol: f64) {
    let value = name.trim_end_matches("_derivatives");
    let l = args[0];
    let at = |x: f64| -> f64 {
        let mut a: Vec<T> = args.iter().map(|&v| T::from_f64(v)).collect();
        a[0] = T::from_f64(x);
        fresh_call(value, &a, "").unwrap()[0].to_f64()
    };
    let t_args: Vec<T> = args.iter().map(|&v| T::from_f64(v)).collect();
    let d: Vec<f64> = fresh_call(name, &t_args, "")
        .unwrap()
        .iter()
        .map(|v| v.to_f64())
        .collect();
    let lt = t_args[0].to_f64();
    assert_eq!(d[0].to_bits(), at(lt).to_bits(), "{name} n at {l}");
    let h = if T::EPSILON.to_f64() > 1e-10 {
        1e-2
    } else {
        1e-4
    } * lt;
    // Central differences at h and h/2, combined by Richardson extrapolation (error O(h^4)).
    let first = |h: f64| (at(lt + h) - at(lt - h)) / (2.0 * h);
    let second = |h: f64| (at(lt + h) - 2.0 * at(lt) + at(lt - h)) / (h * h);
    let cd1 = (4.0 * first(h / 2.0) - first(h)) / 3.0;
    let cd2 = (4.0 * second(h / 2.0) - second(h)) / 3.0;
    if d2_tol.is_infinite() {
        let s1 = d[1].abs().max(d[0].abs());
        assert!(
            (cd1 - d[1]).abs() <= d1_tol * s1,
            "{name} d1 at {l}: {cd1} vs {}",
            d[1]
        );
        return;
    }
    let s1 = d[1].abs().max(d[0].abs());
    let s2 = d[2].abs().max(d[0].abs());
    assert!(
        (cd1 - d[1]).abs() <= d1_tol * s1,
        "{name} d1 at {l}: {cd1} vs {}",
        d[1]
    );
    assert!(
        (cd2 - d[2]).abs() <= d2_tol * s2,
        "{name} d2 at {l}: {cd2} vs {}",
        d[2]
    );
}

#[test]
fn given_each_derivatives_function_when_central_difference_then_agrees_d4_15() {
    let start = std::time::Instant::now();
    let names = [
        "sellmeier_derivatives",
        "cauchy_derivatives",
        "conrady_derivatives",
        "herzberger_derivatives",
        "polynomial_derivatives",
        "formula4_derivatives",
        "gas_derivatives",
        "retro_derivatives",
        "exotic_derivatives",
    ];
    for name in names {
        // Generated points away from a pole: the first derivative is not huge there.
        let rows: Vec<_> = fresh_f64_rows(name)
            .into_iter()
            .filter(|(_, x)| x[1].abs() < 1e3)
            .collect();
        assert!(rows.len() >= 3, "{name}");
        for (args, _) in &rows {
            // Also step through the band to 4 times the generated wavelength.
            for k in [1.0, 1.7, 2.9, 4.0] {
                let mut a = args.clone();
                a[0] *= k;
                central_difference_check::<f64>(name, &a, 1e-7, 1e-4);
                // In f32 the second difference is below rounding: check n and n' only.
                central_difference_check::<f32>(name, &a, 1e-2, f64::INFINITY);
            }
        }
    }
    assert!(start.elapsed().as_secs_f64() < 5.0);
}

#[test]
fn given_air_and_glass_records_in_band_when_evaluated_then_n_is_in_known_range_d4_20() {
    let air: Vec<_> = MATERIALS
        .iter()
        .filter(|r| r.name.starts_with("air"))
        .collect();
    assert_eq!(air.len(), 2);
    for record in &air {
        let n: f64 = refractive_index(record, 0.5876).unwrap();
        assert!((1.00027..=1.00029).contains(&n), "{} {n}", record.name);
        let n32: f32 = refractive_index(record, 0.5876_f32).unwrap();
        assert!(
            (1.000_27..=1.000_29).contains(&n32),
            "{} {n32}",
            record.name
        );
    }
    for record in MATERIALS.iter().filter(|r| !r.name.starts_with("air")) {
        for l in log_band(record.range_um[0], record.range_um[1], 300) {
            let n: f64 = refractive_index(record, l).unwrap();
            assert!((1.0..=4.0).contains(&n), "{} at {l}: {n}", record.name);
            // Round inward so that the caller's f32 wavelength stays in band.
            let mut l32 = <f32 as Float>::from_f64(l);
            if f64::from(l32) < record.range_um[0] {
                l32 = f32::from_bits(l32.to_bits() + 1);
            }
            if f64::from(l32) > record.range_um[1] {
                l32 = f32::from_bits(l32.to_bits() - 1);
            }
            let n32 = refractive_index(record, l32).unwrap();
            assert!(
                (1.0..=4.0).contains(&n32),
                "{} at {l32}: {n32}",
                record.name
            );
        }
    }
}

// D3.5: a subnormal in a slot whose rule allows it is accepted: finite value or NoValue, or
// InvalidInput naming another argument (a cross-argument rule such as tauc_lorentz c < 2 e0).
fn d3_subnormal_accepted<T: Float>() -> usize {
    let subnormal = T::MIN_POSITIVE * T::EPSILON;
    let mut checked = 0;
    for (function, text, args) in d3_seeds::<T>() {
        for slot in (0..args.len()).filter(|&s| d3_rule(&function, s).is_some()) {
            let mut a = args.clone();
            a[slot] = subnormal;
            let got = fresh_call(&function, &a, &text);
            let context = format!("{function} slot {slot} {text}: {got:?}");
            match got {
                Ok(v) => assert!(v.iter().all(|x| x.to_f64().is_finite()), "{context}"),
                Err(Error::NoValue { .. }) => {}
                Err(Error::InvalidInput { name, reason }) => {
                    // A wavelength outside the table or material range breaks the range rule.
                    let range = matches!(
                        (function.as_str(), slot),
                        ("interpolate_nk", 0) | ("refractive_index", 1)
                    );
                    let own = Some(name) == d3_slot_name(&function, slot);
                    assert!(!own || (range && reason.contains("range")), "{context}");
                }
                Err(other) => panic!("{context}: {other:?}"),
            }
            checked += 1;
        }
    }
    checked
}

#[test]
fn given_subnormal_in_an_allowed_slot_when_evaluated_then_accepted_d3_5() {
    assert!(d3_subnormal_accepted::<f64>() > 100);
    assert!(d3_subnormal_accepted::<f32>() > 100);
}

#[test]
fn given_report_when_d3_rows_read_then_each_names_a_passing_test() {
    if !repository_audit_available() {
        return;
    }
    let report = repo_text("docs/sverif/report.md");
    let source = [
        repo_text("tests/sverif.rs"),
        repo_text("tests/sverif/boundary_cases.rs"),
    ]
    .concat();
    for line in report.lines().filter(|s| s.starts_with("| D3.")) {
        let fields: Vec<_> = line.split('|').map(str::trim).collect();
        let Some(rest) = fields[3].split("tests/sverif.rs::").nth(1) else {
            continue;
        };
        let test = rest
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap();
        assert!(
            source.contains(&format!("fn {test}()")),
            "{}: {test}",
            fields[1]
        );
    }
}

#[test]
fn given_repaired_documentation_and_limits_when_audited_then_no_gaps() {
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/sverif")
        .is_dir()
    {
        println!("SKIPPED: docs/sverif folder absent from packaged crate");
        return;
    }
    assert_eq!(number_type_rule_gaps(), Vec::<String>::new());
    assert_eq!(citation_gaps(), Vec::<String>::new());
    assert_eq!(wide_tolerances(), Vec::<String>::new());
}

// Independent fixture expectations are checked before the native bits are used
// as the binding transport reference. A corrupted transport expectation must
// fail inside each binding replay, including the Go tolerance guard.
fn fixture_binding_rows<T: Float>(precision: &str) -> String {
    let mut data = String::new();
    for row in common::rows::<T>()
        .into_iter()
        .filter(|r| r.error.is_none())
    {
        let args: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let values = fresh_call(&row.function, &args, &row.text).unwrap();
        for (i, value) in values.iter().enumerate() {
            let bound = row.k * (T::EPSILON.to_f64() * row.scale[i] + T::MIN_POSITIVE.to_f64());
            assert!((value.to_f64() - row.o[i]).abs() <= bound, "{}", row.text);
        }
        let args = common::hex(&args.iter().map(|x| x.to_f64()).collect::<Vec<_>>());
        let values = common::hex(&values.iter().map(|x| x.to_f64()).collect::<Vec<_>>());
        writeln!(
            data,
            "{}\t{precision}\t{args}\t{values}\t0\t-",
            row.function
        )
        .unwrap();
    }
    data
}

#[test]
fn given_fresh_binding_calls_from_fixture_files_when_expectation_changes_then_replays_fail() {
    if std::env::var_os("SVERIF_BINDINGS").is_none() {
        println!("SKIPPED: binding artifacts are enabled by SVERIF_BINDINGS");
        return;
    }
    for rows in [
        fixture_binding_rows::<f64>("f64"),
        fixture_binding_rows::<f32>("f32"),
    ] {
        let (first, rest) = rows.split_once('\n').unwrap();
        let mut fields: Vec<_> = first.split('\t').collect();
        fields[3] = "7ff8000000000000";
        let mutated = fields.join("\t") + "\n" + rest;
        for (data, success) in [(&rows, true), (&mutated, false)] {
            let node = NUMERIC_NODE.replace("count>500", "count>0");
            let python = NUMERIC_PYTHON.replace("len(rows)>500", "len(rows)>0");
            binding_process("node", &["--input-type=module", "-e", &node], data, success);
            binding_process("python3", &["-c", &python], data, success);
        }
    }
    for rows in [
        fixture_binding_rows::<f64>("f64"),
        fixture_binding_rows::<f32>("f32"),
    ] {
        let controls = rows
            .lines()
            .filter(|line| line.starts_with("photon_energy_ev\t"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        assert!(controls.lines().count() >= 6);
        go_replay(&controls, true);
        go_replay(&mutate_first_value(&controls), false);
    }
    let mut rows = String::new();
    for row in common::exact_rows()
        .into_iter()
        .filter(|r| r.error.is_none())
    {
        let value = match row.function.as_str() {
            "material" => row.value.split('|').next().unwrap().to_owned(),
            "find" if row.value != "none" => MATERIALS[row.value.parse::<usize>().unwrap()]
                .name
                .to_owned(),
            _ => row.value,
        };
        writeln!(rows, "{}\texact\t{}\t{value}", row.function, row.text).unwrap();
    }
    let (first, rest) = rows.split_once('\n').unwrap();
    let mutated = format!("{first}x\n{rest}");
    for (data, success) in [(&rows, true), (&mutated, false)] {
        for script in [EXACT_C, EXACT_PYTHON] {
            binding_process(
                "python3",
                &["-c", &format!("{PY_COMMON}{script}")],
                data,
                success,
            );
        }
        binding_process(
            "node",
            &["--input-type=module", "-e", EXACT_NODE],
            data,
            success,
        );
        // Go's exact lookup transport marks a present record explicitly.
        let go_data = data
            .lines()
            .map(|line| {
                let mut f: Vec<String> = line.split('\t').map(str::to_owned).collect();
                if matches!(f[0].as_str(), "material" | "find") && f[3] != "none" {
                    f[3] = format!("present {}", f[3]);
                }
                f.join("\t")
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        go_replay(&go_data, success);
    }
}

#[test]
fn given_fresh_binding_calls_with_incomplete_rows_when_python_called_then_argument_is_named() {
    if std::env::var_os("SVERIF_BINDINGS").is_none() {
        println!("SKIPPED: binding artifacts are enabled by SVERIF_BINDINGS");
        return;
    }
    let python = r"
import pyrmathmaterialsoptical as api
for suffix in ('', '_f32'):
    for name, head, field, width in [('cauchy', (1.,1.), 'terms', 2), ('lorentz', (1.,1.), 'oscillators', 3), ('brendel_bormann', (1.,1.,0.,0.), 'oscillators', 4), ('interpolate_nk', (1.,), 'table', 3)]:
        for size in (width-1, width+1):
            try:
                getattr(api, name+suffix)(*head, [[1.] * size, [2.] * size])
            except api.InvalidInputError as e:
                assert e.name == field, (name, e.name, field)
                assert e.kind == api.ErrorKind.INVALID_INPUT
            else:
                raise AssertionError((name, suffix, size, 'silently padded or truncated row'))
";
    binding_process("python3", &["-c", python], "", true);
    let node = r"
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {load} from './wasm/js/materials-optical.js';
const m=await load(await WebAssembly.compile(fs.readFileSync('target/wasm/ricemath_materials_optical_wasm.wasm')));
for (const ty of ['f64','f32']) {
  for (const [name,head,width] of [['cauchy',[1,1],2],['lorentz',[1,1],3],['brendel_bormann',[1,1,0,0],4],['interpolate_nk',[1],3]]) {
    for (const n of [width-1,width+1]) {
      assert.throws(()=>m[ty].call(name,[...head,...Array(n).fill(1)]), e=>e.status===100 && e.message.includes('whole rows'));
    }
  }
}
";
    binding_process("node", &["--input-type=module", "-e", node], "", true);
}

#[test]
fn given_open_findings_when_followups_read_then_each_has_disposition_and_evidence() {
    if !repository_audit_available() {
        return;
    }
    let followups = repo_text("docs/sverif/followups.md");
    let ledger = followups
        .split("## Repair disposition (current checkout)")
        .nth(1)
        .unwrap();
    let report = repo_text("docs/sverif/report.md");
    for row in report.lines().filter(|line| line.starts_with("| D")) {
        let fields: Vec<_> = row.split('|').map(str::trim).collect();
        if matches!(fields[2], "no" | "SKIPPED") {
            assert!(
                ledger.contains(fields[1]),
                "missing disposition: {}",
                fields[1]
            );
        }
    }
    for group in [
        "R4-1", "R4-2", "R4-3", "R4-4", "R4-5", "R4-6", "D1.8", "D1.12", "D2.23",
    ] {
        assert!(ledger.contains(group), "missing finding: {group}");
    }
    assert!(ledger.contains("repaired") && ledger.contains("open"));
}
