use std::time::Instant;
use std::hint::black_box;
use another_game::{first_wins_parity, first_wins_bitwise};
use std::fs;

fn main() {
    let test_dir = "tests/inout";
    let mut test_cases = Vec::new();

    if let Ok(entries) = fs::read_dir(test_dir) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("in") {
                let output_file = path.with_extension("out");
                if output_file.exists() {
                    test_cases.push(path);
                }
            }
        }
    }

    if test_cases.is_empty() {
        println!("No test cases found. Run `cargo build` first.");
        return;
    }

    test_cases.sort();

    println!("{:>10} | {:>15} | {:>15} | {:>15}",
             "n", "Parity (ms)", "Bitwise (ms)", "Diff (ms)");
    println!("{:-<10}-+-{:-<15}-+-{:-<15}-+-{:-<15}", "", "", "", "");

    for input_file in &test_cases {
        let content = fs::read_to_string(input_file).unwrap();
        let mut lines = content.lines();

        let t: usize = lines.next().unwrap().trim().parse().unwrap_or(0);
        let mut total_n = 0;
        let mut heaps = Vec::new();

        for _ in 0..t {
            let n: usize = lines.next().unwrap().trim().parse().unwrap_or(0);
            total_n += n;
            let nums: Vec<u64> = lines
                .next()
                .unwrap_or("")
                .split_whitespace()
                .map(|x| x.parse().unwrap_or(0))
                .collect();
            heaps.extend(nums);
        }

        if heaps.is_empty() {
            continue;
        }

        let start = Instant::now();
        let _ = black_box(first_wins_parity(&heaps));
        let dur_parity = start.elapsed();

        let start = Instant::now();
        let _ = black_box(first_wins_bitwise(&heaps));
        let dur_bitwise = start.elapsed();

        let parity_ms = dur_parity.as_secs_f64() * 1000.0;
        let bitwise_ms = dur_bitwise.as_secs_f64() * 1000.0;
        let diff_ms = parity_ms - bitwise_ms;

        println!(
            "{:>10} | {:>15.2} | {:>15.2} | {:>15.2}",
            total_n, parity_ms, bitwise_ms, diff_ms
        );
    }
}