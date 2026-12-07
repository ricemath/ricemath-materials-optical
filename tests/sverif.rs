//! Release verification: independent fixture evidence, edge checks and documented regressions.
mod common;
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
    let report = include_str!("../docs/sverif/report.md");
    for line in include_str!("../docs/sverif/dod.md")
        .lines()
        .filter(|s| s.starts_with("| D"))
    {
        let id = line.split('|').nth(1).unwrap().trim();
        assert_eq!(
            report
                .lines()
                .filter(|s| s.starts_with(&format!("| {id} |")))
                .count(),
            1,
            "{id}"
        );
    }
    for line in report.lines().filter(|line| line.starts_with("| D")) {
        let fields: Vec<_> = line.split('|').collect();
        assert!(
            matches!(fields[2].trim(), "yes" | "no" | "SKIPPED"),
            "{line}"
        );
        assert!(!fields[3].trim().is_empty(), "missing evidence: {line}");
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

#[test]
fn given_fresh_binding_calls_when_replayed_then_native_bits_and_mutation_guards_match() {
    if std::env::var_os("SVERIF_BINDINGS").is_none() {
        return; // The gate enables this after building the C and wasm artifacts.
    }
    let rows = binding_rows::<f64>("f64") + &binding_rows::<f32>("f32");
    assert_ne!(rows, "");
    let node = r"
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
    let python = r"
import concurrent.futures, importlib.util, struct, sys
import ricemath_materials_optical as api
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
    let (first, rest) = rows.split_once('\n').unwrap();
    let mut fields: Vec<_> = first.split('\t').collect();
    assert_eq!(fields[4], "0");
    fields[3] = "7ff8000000000000";
    let mutated = fields.join("\t") + "\n" + rest;
    for (data, success) in [(&rows, true), (&mutated, false)] {
        binding_process("node", &["--input-type=module", "-e", node], data, success);
        binding_process("python3", &["-c", python], data, success);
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
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"

	m "m"
)

func main() {
	fns := map[string]func(float64) (float64, error){
		"photon_energy_ev":              m.PhotonEnergyEv[float64],
		"wavelength_um":                 m.WavelengthUm[float64],
		"wavenumber_per_cm":             m.WavenumberPerCm[float64],
		"wavelength_from_wavenumber_um": m.WavelengthFromWavenumberUm[float64],
		"frequency_thz":                 m.FrequencyThz[float64],
		"wavelength_from_frequency_um":  m.WavelengthFromFrequencyUm[float64],
	}
	s := bufio.NewScanner(os.Stdin)
	for s.Scan() {
		f := strings.Split(s.Text(), "\t")
		bits, _ := strconv.ParseUint(f[2], 16, 64)
		v, err := fns[f[0]](math.Float64frombits(bits))
		got, kind := "", "0"
		if err != nil {
			kind = "1"
			if strings.HasPrefix(err.Error(), "no value") {
				kind = "2"
			}
		} else {
			got = fmt.Sprintf("%016x", math.Float64bits(v))
		}
		if got != f[3] || kind != f[4] {
			fmt.Fprintln(os.Stderr, "mismatch", f[0], got, f[3], kind, f[4])
			os.Exit(1)
		}
	}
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

#[test]
fn given_go_and_concurrent_wasm_bindings_when_fresh_calls_run_then_outputs_match_native() {
    if std::env::var_os("SVERIF_BINDINGS").is_none() {
        return; // The gate enables this after building the wasm artifact.
    }
    let rows = binding_rows::<f64>("f64");
    let names = [
        "photon_energy_ev",
        "wavelength_um",
        "wavenumber_per_cm",
        "wavelength_from_wavenumber_um",
        "frequency_thz",
        "wavelength_from_frequency_um",
    ];
    let kept: Vec<_> = rows
        .lines()
        .filter(|l| names.contains(&l.split('\t').next().unwrap()))
        .collect();
    let unit = kept.join("\n") + "\n";
    assert!(unit.lines().count() >= 6);
    // Go: a temporary module in target/ replaces the Go module by path.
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
    let mut mutated = unit.clone();
    let first = mutated.find("\t0\t").unwrap();
    mutated.replace_range(first..first + 3, "\t1\t");
    for (data, success) in [(&unit, true), (&mutated, false)] {
        binding_process(
            "sh",
            &["-c", &format!("cd {go_dir} && GOFLAGS=-mod=mod go run .")],
            data,
            success,
        );
    }
    // Wasm: four worker threads each load a fresh module and replay every row.
    binding_process(
        "node",
        &["--input-type=module", "-e", WORKER_NODE],
        &unit,
        true,
    );
    binding_process(
        "node",
        &["--input-type=module", "-e", WORKER_NODE],
        &mutated,
        false,
    );
}

include!("sverif/boundary_cases.rs");

// F3 audit: documentation claims (D6) and test expectations (D7), read from the repository files.

fn repo_text(path: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn repo_files(dir: &str, ext: &str) -> Vec<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(root.join(dir))
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(ext))
        .map(|n| format!("{dir}/{n}"))
        .collect();
    names.sort();
    names
}

struct Spec {
    path: String,
    module: String,
    functions: Vec<String>,
    signatures: Vec<String>,
    range_note: String,
    citations: Vec<(String, String, String)>,
    types: String,
    tests: Vec<String>,
}

fn field<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|l| l.strip_prefix(key))
        .map_or("", |v| v.trim().trim_matches('"'))
}

fn specs() -> Vec<Spec> {
    repo_files("spec", ".yaml")
        .into_iter()
        .map(|path| {
            let text = repo_text(&path);
            let list = |key: &str| -> Vec<String> {
                field(&text, key)
                    .trim_matches(['[', ']'])
                    .split(',')
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty())
                    .collect()
            };
            let block: Vec<&str> = text
                .lines()
                .skip_while(|l| !l.starts_with("signatures:"))
                .skip(1)
                .take_while(|l| l.starts_with("  "))
                .map(str::trim)
                .collect();
            let signatures = block
                .join(" ")
                .split("pub fn ")
                .filter(|s| !s.trim().is_empty())
                .map(|s| format!("pub fn {}", s.trim()))
                .collect();
            let mut citations = Vec::new();
            let mut lines = text.lines().skip_while(|l| !l.starts_with("citations:"));
            while let Some(line) = lines.next() {
                if let Some(source) = line.trim().strip_prefix("- source:") {
                    let locator = lines.next().unwrap_or("").trim().replace('"', "");
                    let read = lines.next().unwrap_or("").trim().replace('"', "");
                    citations.push((source.trim().trim_matches('"').to_owned(), locator, read));
                } else if !line.starts_with(' ') && !line.starts_with("citations:") {
                    break;
                }
            }
            let tests = text
                .lines()
                .filter_map(|l| l.trim().strip_prefix("test:"))
                .map(|t| t.trim().to_owned())
                .collect();
            Spec {
                module: field(&text, "module:").to_owned(),
                functions: list("functions:"),
                range_note: field(&text, "range_note:").to_owned(),
                types: field(&text, "types:").to_owned(),
                signatures,
                citations,
                tests,
                path,
            }
        })
        .collect()
}

/// The `///` doc block above `pub fn name` in `src/<module>.rs`, or `None` when absent.
fn fn_doc(module: &str, name: &str) -> Option<String> {
    let text = repo_text(&format!("src/{module}.rs"));
    let lines: Vec<&str> = text.lines().collect();
    let at = lines.iter().position(|l| {
        let t = l.trim_start();
        t.starts_with(&format!("pub fn {name}<")) || t.starts_with(&format!("pub fn {name}("))
    })?;
    let mut doc: Vec<&str> = lines[..at]
        .iter()
        .rev()
        .take_while(|l| l.trim_start().starts_with("///") || l.trim_start().starts_with("#["))
        .filter_map(|l| l.trim_start().strip_prefix("///"))
        .collect();
    doc.reverse();
    Some(doc.join("\n"))
}

fn signature_args(signature: &str) -> Vec<String> {
    let inner = signature
        .split_once('(')
        .and_then(|(_, rest)| rest.rsplit_once(") ->").or_else(|| rest.rsplit_once(')')))
        .map_or("", |(args, _)| args);
    let mut depth = 0_i32;
    let mut args = Vec::new();
    let mut current = String::new();
    for c in inner.chars() {
        match c {
            '<' | '[' | '(' => depth += 1,
            '>' | ']' | ')' => depth -= 1,
            ',' if depth == 0 => {
                args.push(core::mem::take(&mut current));
                continue;
            }
            _ => {}
        }
        current.push(c);
    }
    args.push(current);
    args.iter()
        .filter_map(|a| a.split_once(':').map(|(n, _)| n.trim().to_owned()))
        .filter(|n| !n.is_empty())
        .collect()
}

/// D6.1: differences between the errors and bounds of each spec and the doc of its functions.
fn doc_spec_differences() -> Vec<String> {
    let mut out = Vec::new();
    for spec in specs() {
        for name in &spec.functions {
            let Some(own) = fn_doc(&spec.module, name) else {
                out.push(format!(
                    "{}: no doc for pub fn {name} in src/{}.rs",
                    spec.path, spec.module
                ));
                continue;
            };
            // A derivative doc delegates its rules and errors to its base function by link.
            let base = own
                .split("errors of [`")
                .nth(1)
                .and_then(|r| r.split_once('`'))
                .map(|(b, _)| b.to_owned());
            let doc = match base.as_deref().and_then(|b| fn_doc(&spec.module, b)) {
                Some(base_doc) => format!("{own}\n{base_doc}"),
                None => own,
            };
            let Some(signature) = spec
                .signatures
                .iter()
                .find(|s| s.contains(&format!("fn {name}<")) || s.contains(&format!("fn {name}(")))
            else {
                out.push(format!("{}: no signature for {name}", spec.path));
                continue;
            };
            let fallible = signature.contains("Result<");
            if fallible != doc.contains("# Errors") {
                out.push(format!(
                    "{}: {name} Result={fallible} but # Errors section={}",
                    spec.path, !fallible
                ));
            }
            if fallible && !doc.contains("InvalidInput") {
                out.push(format!(
                    "{}: {name} doc does not name InvalidInput",
                    spec.path
                ));
            }
            let note = spec.range_note.to_lowercase();
            if fallible
                && (note.contains("novalue") || note.contains("nonfinite"))
                && !doc.contains("NoValue")
            {
                out.push(format!(
                    "{}: {name} spec names NoValue, doc does not",
                    spec.path
                ));
            }
            for variant in doc.split("Error::").skip(1) {
                let v: String = variant
                    .chars()
                    .take_while(char::is_ascii_alphanumeric)
                    .collect();
                if !matches!(v.as_str(), "InvalidInput" | "NoValue") {
                    out.push(format!(
                        "{}: {name} doc names unknown Error::{v}",
                        spec.path
                    ));
                }
            }
            for arg in signature_args(signature) {
                if fallible && !doc.contains(&arg) && !spec.range_note.contains(&arg) {
                    out.push(format!(
                        "{}: {name} argument {arg} has a bound in neither doc nor spec",
                        spec.path
                    ));
                }
            }
        }
    }
    out
}

/// D6.3: the number-type rule (D45) in the doc of one function per class.
fn number_type_rule_gaps() -> Vec<String> {
    let mut out = Vec::new();
    for (module, name) in [
        ("sellmeier", "sellmeier"),
        ("tabulated", "interpolate_nk"),
        ("optical", "photon_energy_ev"),
        ("materials", "refractive_index"),
    ] {
        let doc = fn_doc(module, name).unwrap_or_default();
        if !(doc.contains("f32") || doc.contains("number type") || doc.contains("caller")) {
            out.push(format!(
                "src/{module}.rs: {name} doc states no number-type rule"
            ));
        }
    }
    let complex = repo_text("src/complex.rs");
    if !complex
        .lines()
        .any(|l| l.starts_with("//") && (l.contains("f32") || l.contains("number type")))
    {
        out.push("src/complex.rs: Complex doc states no number-type rule".to_owned());
    }
    out
}

/// D6.6: spec citations against the module doc and PROVENANCE.md, and the `read: none` locator rule.
fn citation_gaps() -> Vec<String> {
    let provenance = repo_text("PROVENANCE.md");
    let mut out = Vec::new();
    for spec in specs() {
        let source_text = repo_text(&format!("src/{}.rs", spec.module));
        for (source, locator, read) in &spec.citations {
            if read == "read: none" && locator != "locator: missing" {
                out.push(format!("{}: {locator} with {read}", spec.path));
            }
            // The key is the first word of five or more letters: an author, a database or a term.
            let key = source
                .split(|c: char| !c.is_alphanumeric() && c != '.' && c != '-')
                .map(|w| w.trim_end_matches('.'))
                .find(|w| w.chars().filter(char::is_ascii_alphabetic).count() >= 5)
                .unwrap_or(source)
                .to_owned();
            if !source_text.contains(&key) {
                out.push(format!(
                    "{}: citation {key:?} not in src/{}.rs",
                    spec.path, spec.module
                ));
            }
            if !provenance.contains(&key) {
                out.push(format!(
                    "{}: citation {key:?} not in PROVENANCE.md",
                    spec.path
                ));
            }
        }
    }
    out
}

/// D6.7: PLAN.md accuracy table, README and CHANGELOG against docs/validation-report.json.
fn accuracy_table_gaps() -> Vec<String> {
    let plan = repo_text("PLAN.md");
    let readme = repo_text("README.md");
    let changelog = repo_text("CHANGELOG.md");
    let mut out = Vec::new();
    for line in repo_text("docs/validation-report.json")
        .lines()
        .filter(|l| l.contains("\"function\""))
    {
        let get = |key: &str| {
            line.split(&format!("\"{key}\":"))
                .nth(1)
                .map_or("", |r| {
                    r.split([',', '}']).next().unwrap_or("").trim_matches('"')
                })
                .to_owned()
        };
        let (name, ty, worst) = (get("function"), get("type"), get("worst"));
        let column = match ty.as_str() {
            "f64" => 2,
            "f32" => 3,
            _ => 4,
        };
        let numeric = |v: &str| v.parse::<f64>().ok();
        let found = plan
            .lines()
            .filter(|l| l.starts_with(&format!("| `{name}` |")))
            .any(|r| r.split('|').nth(column).map(str::trim).and_then(numeric) == numeric(&worst));
        if !found && column < 4 {
            out.push(format!(
                "PLAN.md accuracy table: {name} {ty} is not {worst}"
            ));
        }
        for (file, text) in [("README.md", &readme), ("CHANGELOG.md", &changelog)] {
            if !text.contains(&format!("`{name}`")) && !text.contains(&format!("{name}(")) {
                out.push(format!("{file}: {name} not listed"));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Names of the public functions of every spec.
fn public_functions() -> Vec<String> {
    let mut names: Vec<String> = specs().into_iter().flat_map(|s| s.functions).collect();
    names.sort();
    names.dedup();
    names
}

/// D7.2: an `expected`, `want` or `reference` binding that calls a public function of the crate.
/// The one allowed case is the D45 cross-type check in this file: its f64 reference is itself
/// replayed against the independent fixtures (route O) in tests/materials.rs.
fn expected_from_crate() -> Vec<String> {
    let functions = public_functions();
    let mut out = Vec::new();
    for file in repo_files("tests", ".rs") {
        let text = repo_text(&file);
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim_start();
            if !["let expected", "let want", "let reference"]
                .iter()
                .any(|p| t.starts_with(p))
            {
                continue;
            }
            let next = if t.ends_with(';') {
                ""
            } else {
                lines.get(i + 1).map_or("", |l| l.trim())
            };
            let binding = format!("{t} {next}");
            let rhs = binding.split_once('=').map_or("", |(_, r)| r);
            for f in &functions {
                if rhs.contains(&format!("{f}(")) || rhs.contains(&format!("{f}::<")) {
                    let allowed = file == "tests/sverif.rs" && f == "refractive_index";
                    if !allowed {
                        out.push(format!("{file}:{}: expected value from {f}", i + 1));
                    }
                }
            }
        }
    }
    out
}

/// D7.3: tolerances wider than a spec allows (a relative 1e-6 or wider literal tolerance).
fn wide_tolerances() -> Vec<String> {
    let mut out = Vec::new();
    for file in repo_files("tests", ".rs") {
        for (i, line) in repo_text(&file).lines().enumerate() {
            let t = line.trim_start();
            // A finite-difference check carries truncation error; it is route P, not a fixture bound.
            if t.starts_with("//") || t.contains("(plus - ") || t.contains("+ minus)") {
                continue;
            }
            for wide in ["1e-6", "1e-5", "1e-4", "1e-3", "1e-2"] {
                if t.contains(wide) && (t.contains("abs()") || t.contains("tol")) {
                    out.push(format!("{file}:{}: {}", i + 1, t));
                }
            }
        }
    }
    out
}

/// D7.4: `#[ignore]` without a reason, `#[allow(` or `noqa` in sources and tests.
fn lint_switch_offs() -> Vec<String> {
    let mut out = Vec::new();
    for dir in [
        "src",
        "tests",
        "capi/src",
        "wasm/src",
        "tools/lint",
        "tools/oracle",
    ] {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        let mut files: Vec<String> = entries
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| {
                std::path::Path::new(n)
                    .extension()
                    .is_some_and(|e| e == "rs" || e == "py")
            })
            .collect();
        files.sort();
        for name in files {
            let path = format!("{dir}/{name}");
            for (i, line) in repo_text(&path).lines().enumerate() {
                let t = line.trim_start();
                let code = !t.starts_with("//") && !t.contains("\"#[") && !t.contains("'#[");
                let ignore = t.starts_with("#[ignore") && !t.contains("= \"");
                let allow = t.starts_with("#[allow(") || t.starts_with("#![allow(");
                let noqa = t.contains(concat!("# no", "qa"));
                if code && (ignore || allow || noqa) {
                    out.push(format!("{path}:{}: {t}", i + 1));
                }
            }
        }
    }
    out
}

/// D7.7: each spec lists f32 and f64, and its test files use both types.
fn type_coverage_gaps() -> Vec<String> {
    let mut out = Vec::new();
    for spec in specs() {
        if !(spec.types.contains("f32") && spec.types.contains("f64")) {
            out.push(format!("{}: types {}", spec.path, spec.types));
        }
        let mut tests = spec.tests.clone();
        tests.dedup();
        for test in tests {
            let text = repo_text(&test);
            if !(text.contains("f32") && text.contains("f64")) {
                out.push(format!("{test}: not both f32 and f64"));
            }
            // Fixture error rows replayed by tests/common name the argument of each InvalidInput.
            if !text.contains("InvalidInput") && !text.contains("common::") {
                out.push(format!("{test}: no InvalidInput case"));
            }
        }
    }
    out
}

/// D7.8: the hard cases of PLAN.md named in the fixture notes of each family that has them.
fn hard_case_gaps() -> Vec<String> {
    let mut out = Vec::new();
    for (spec, needles) in [
        (
            "spec/sellmeier.yaml",
            &["2^-30", "2^-20", "2^-10", "at a resonance"][..],
        ),
        ("spec/oscillator.yaml", &["2^-30", "2^-20", "resonance"][..]),
        ("spec/optical.yaml", &["n near k"][..]),
        ("spec/tabulated.yaml", &["2^-40"][..]),
    ] {
        let note = field(&repo_text(spec), "range_note:").to_owned();
        for needle in needles {
            if !note.contains(needle) {
                out.push(format!("{spec}: range_note lacks {needle}"));
            }
        }
    }
    out
}

/// D7.5: the replay guard and each binding replay feed a broken value and expect a failure.
fn guard_gaps() -> Vec<String> {
    let mut out = Vec::new();
    let guard = repo_text("tests/replay_guard.rs");
    if !guard.contains("#[should_panic")
        && !guard.contains("is_err()")
        && !guard.contains("catch_unwind")
    {
        out.push("tests/replay_guard.rs: no broken-value failure check".to_owned());
    }
    let own = repo_text("tests/sverif.rs");
    for marker in ["(&mutated, false)", "&mutated,\n        false"] {
        if !own.contains(marker) {
            out.push(format!("tests/sverif.rs: no mutated replay {marker:?}"));
        }
    }
    out
}

type Check = (&'static str, fn() -> Vec<String>);

const AUDITS: [Check; 10] = [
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
    for file in repo_files("tests", ".rs") {
        let rows: Vec<&str> = report
            .lines()
            .filter(|l| l.starts_with(&format!("| {file} |")))
            .collect();
        assert_eq!(rows.len(), 1, "{file}: one audit row in the report");
        let fields: Vec<&str> = rows[0].split('|').map(str::trim).collect();
        assert!(
            matches!(fields[2], "fixture" | "literal" | "property" | "harness"),
            "{}",
            rows[0]
        );
        assert_eq!(fields[3], "none from the crate", "{}", rows[0]);
        let uses_fixtures = repo_text(&file).contains("common::");
        assert_eq!(
            fields[2] == "fixture",
            uses_fixtures
                && file != "tests/sverif.rs"
                && file != "tests/fixtures.rs"
                && file != "tests/replay_guard.rs",
            "{}",
            rows[0]
        );
    }
}

#[test]
fn given_audit_checks_when_run_then_report_verdicts_match() {
    let report = repo_text("docs/sverif/report.md");
    for (id, check) in AUDITS {
        let gaps = check();
        let row = report
            .lines()
            .find(|l| l.starts_with(&format!("| {id} |")))
            .unwrap_or_else(|| panic!("{id}: no report row"));
        let fields: Vec<&str> = row.split('|').map(str::trim).collect();
        let verdict = if gaps.is_empty() { "yes" } else { "no" };
        assert_eq!(fields[2], verdict, "{id}: {gaps:#?}");
        assert!(
            fields[3].contains(&format!("audit: {} gaps", gaps.len())),
            "{id}: evidence must state `audit: {} gaps`: {gaps:#?}",
            gaps.len()
        );
    }
}
