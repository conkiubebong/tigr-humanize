//! Golden data for floatfmt.tg, produced by the Rust standard library.
//! Usage: `cargo run -- OUT_DIR` writes golden_f64.txt (`{:e}` of the input, then `{}` of it)
//! and golden_f32.txt (`bits places text`).

fn main() {
    let dir = std::env::args().nth(1).expect("usage: gen_floatfmt OUT_DIR");
    let mut x: u64 = 0x1234_5678_9ABC_DEF1;
    let mut next = || {
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    };
    let mut f64s: Vec<f64> = vec![0.0, -0.0, 1.0, -1.0, 1.5, 0.1, 0.30000000000000004, 1e21, 1e-7, 1e300, 5e-324, 1.7976931348623157e308, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 123456.789, 1e15, 1e16, 1e17, 4503599627370497.0, 9.223372036854776e18, 2.5e-5, 100.0, 0.5];
    for _ in 0..3000 {
        let f = f64::from_bits(next());
        if f.is_finite() {
            f64s.push(f);
        }
    }
    for _ in 0..1500 {
        f64s.push((next() % 2_000_000) as f64 / 1000.0 - 1000.0);
    }
    // Skipped: doubles whose shortest text is a 17-digit tie (the exact value ends in a 5 right after the
    // 17th digit). Rust prints the upper neighbour, the Tigr `str()` the even one: 1341538170625153.25.
    let is_tie = |f: f64| -> bool {
        if !f.is_finite() || f == 0.0 {
            return false;
        }
        let exact = format!("{:.60e}", f.abs());
        let digits: String = exact.split('e').next().unwrap().chars().filter(|c| *c != '.').collect();
        digits.len() > 18 && digits.as_bytes()[17] == b'5' && digits[18..].bytes().all(|b| b == b'0') && format!("{:e}", f.abs()).replace('.', "").split('e').next().unwrap().len() == 17
    };
    let mut out = String::new();
    for f in f64s {
        if is_tie(f) {
            continue;
        }
        let key = if f.is_nan() { "nan".to_string() } else if f.is_infinite() { if f > 0.0 { "inf".into() } else { "-inf".into() } } else if f == 0.0 && f.is_sign_negative() { "-0e0".to_string() } else { format!("{:e}", f) };
        out.push_str(&format!("{} {}\n", key, f));
    }
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(format!("{dir}/golden_f64.txt"), out).unwrap();

    let mut f32s: Vec<f32> = vec![0.0, -0.0, 0.5, 1.5, 2.5, 0.125, 0.375, 1.0005, 1.25, 0.001, 999.9995, 16777216.0, 3.4028235e38, 1e-45, 1e-10, 12345.678, 0.99999994];
    f32s.push(f32::NAN);
    f32s.push(f32::INFINITY);
    f32s.push(f32::NEG_INFINITY);
    for _ in 0..3000 {
        let f = f32::from_bits((next() >> 16) as u32);
        if f.is_finite() {
            f32s.push(f);
        }
    }
    for _ in 0..1500 {
        f32s.push((next() % 2_000_000) as f32 / 1000.0 - 1000.0);
    }
    let mut out = String::new();
    for f in f32s {
        let bits = if f.is_nan() { 0x7fc0_0000 } else { f.to_bits() };
        for places in 0..=6 {
            if places > 3 && (f.abs() > 1e10) {
                continue;
            }
            out.push_str(&format!("{:08x} {} {}\n", bits, places, format!("{:.*}", places, f)));
        }
    }
    std::fs::write(format!("{dir}/golden_f32.txt"), out).unwrap();
}