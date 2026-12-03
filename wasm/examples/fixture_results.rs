//! Export native ABI results for every generated fixture row, for language replays.
use core::error::Error;
use ricemath_materials_optical::Float;
use ricemath_materials_optical_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

type Result<T> = core::result::Result<T, Box<dyn Error>>;

fn required<'a>(value: Option<&'a str>, what: &str) -> Result<&'a str> {
    value.ok_or_else(|| io::Error::other(format!("missing {what}")).into())
}

fn unescape(source: &str) -> Result<String> {
    let mut text = String::new();
    let mut chars = source.chars();
    while let Some(c) = chars.next() {
        text.push(if c == '\\' {
            match chars.next() {
                Some('n') => '\n',
                Some('r') => '\r',
                Some('t') => '\t',
                Some('\\') => '\\',
                _ => return Err(io::Error::other("invalid text escape").into()),
            }
        } else {
            c
        });
    }
    Ok(text)
}

fn arguments(name: &str, source: &str) -> Result<Vec<f64>> {
    let (prefix, text) = match name {
        "parse_formula" | "find" => (None, Some(source)),
        "parse_tabulated" => {
            let (capacity, text) = source
                .split_once(',')
                .ok_or_else(|| io::Error::other("missing table capacity"))?;
            (Some(capacity.parse()?), Some(text))
        }
        _ => (None, None),
    };
    if let Some(text) = text {
        let mut args: Vec<f64> = prefix.into_iter().collect();
        args.extend(unescape(text)?.bytes().map(f64::from));
        Ok(args)
    } else if source == "-" {
        Ok(Vec::new())
    } else {
        let mut args: Vec<f64> = source
            .split(',')
            .map(str::parse)
            .collect::<core::result::Result<_, _>>()?;
        // Match the existing oscillator test adapters for legacy invalid-slice rows.
        if name == "brendel_bormann" && args.len() == 9 {
            args.remove(4);
        }
        if name == "drude_lorentz" {
            let tail = args.len().saturating_sub(4);
            args.resize(args.len() + (3 - tail % 3) % 3, 0.0);
        }
        Ok(args)
    }
}

fn bits(values: &[f64]) -> String {
    if values.is_empty() {
        "-".into()
    } else {
        values
            .iter()
            .map(|v| format!("{:016x}", v.to_bits()))
            .collect::<Vec<_>>()
            .join(",")
    }
}

fn replay<T: Float>(source: &str, count: &mut usize, out: &mut impl Write) -> Result<()> {
    for line in source
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .skip(1)
    {
        let mut columns = line.split('\t');
        let name = required(columns.next(), "function")?;
        let args = arguments(name, required(columns.next(), "args")?)?;
        let expected = required(columns.next(), "error")?;
        let function = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == name.as_bytes())
            .ok_or_else(|| io::Error::other(format!("unknown function {name}")))?;
        let mut values = Vec::new();
        let (status, field) = match call::<T>(u32::try_from(function)?, &args, &mut values) {
            Ok(()) => (0, String::new()),
            Err(Fault::Core(fault)) => {
                let detail = fault.detail();
                let bytes = detail
                    .field
                    .iter()
                    .take_while(|c| **c != 0)
                    .flat_map(|c| c.to_ne_bytes())
                    .collect();
                (detail.code, String::from_utf8(bytes)?)
            }
            Err(Fault::BadCall(reason)) => {
                return Err(io::Error::other(format!("{name}: BadCall: {reason}")).into());
            }
        };
        let actual = match status & 255 {
            0 => "-".into(),
            1 => format!("InvalidInput:{field}"),
            2 => "NoValue".into(),
            _ => format!("unexpected status {status}"),
        };
        if actual != expected {
            return Err(
                io::Error::other(format!("{name}: expected {expected}, got {actual}")).into(),
            );
        }
        *count += 1;
        writeln!(
            out,
            "R\tf{}\t{function}\t{count}\t{}\t{}\t{status}\t{}",
            if T::MANTISSA_DIGITS == 53 { 64 } else { 32 },
            bits(&args),
            bits(&values),
            if field.is_empty() { "-" } else { &field }
        )?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    replay::<f64>(
        include_str!("../../tests/fixtures/exact.tsv"),
        &mut count,
        &mut out,
    )?;
    macro_rules! both {
        ($path:literal) => {
            replay::<f64>(
                include_str!(concat!("../../tests/", $path, ".tsv")),
                &mut count,
                &mut out,
            )?;
            replay::<f32>(
                include_str!(concat!("../../tests/", $path, "_f32.tsv")),
                &mut count,
                &mut out,
            )?;
        };
    }
    replay::<f64>(
        include_str!("../../tests/fixtures/values.tsv"),
        &mut count,
        &mut out,
    )?;
    replay::<f32>(
        include_str!("../../tests/fixtures/values_f32.tsv"),
        &mut count,
        &mut out,
    )?;
    both!("data/cauchy_derivatives");
    both!("data/forms_derivatives");
    both!("data/polynomial_derivatives");
    both!("data/optical_units");
    both!("data/tauc_lorentz");
    both!("data/kk_table");
    writeln!(out, "END {count}")?;
    out.flush()?;
    Ok(())
}
