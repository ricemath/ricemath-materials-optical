//! Tells if this processor has an x86-64 level. Build: `rustc -O cpu.rs`. Run: `cpu <baseline|x86-64-v3|x86-64-v4>`.
//! Exit code 0 and the word `yes` when the level is present, exit code 1 and `no` when it is not,
//! exit code 2 for a level name that is not known.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v3() -> bool {
    is_x86_feature_detected!("avx")
        && is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("bmi1")
        && is_x86_feature_detected!("bmi2")
        && is_x86_feature_detected!("f16c")
        && is_x86_feature_detected!("fma")
        && is_x86_feature_detected!("lzcnt")
        && is_x86_feature_detected!("movbe")
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v4() -> bool {
    has_v3()
        && is_x86_feature_detected!("avx512f")
        && is_x86_feature_detected!("avx512bw")
        && is_x86_feature_detected!("avx512cd")
        && is_x86_feature_detected!("avx512dq")
        && is_x86_feature_detected!("avx512vl")
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v3() -> bool {
    false
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v4() -> bool {
    false
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    let present = match level.as_str() {
        "baseline" => true,
        "x86-64-v3" => has_v3(),
        "x86-64-v4" => has_v4(),
        _ => std::process::exit(2),
    };
    println!("{}", if present { "yes" } else { "no" });
    std::process::exit(i32::from(!present));
}
