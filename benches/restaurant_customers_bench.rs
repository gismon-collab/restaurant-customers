use restaurant_customers::{
    max_customers_sweep,
    max_customers_two_pointers,
};

use std::hint::black_box;
use std::time::{Duration, Instant};

const CUSTOMERS: [(u64, u64); 3] = [(5, 8), (2, 4), (3, 9)];
const EXPECTED: usize = 2;

const ITERATIONS: usize = 1_000_000;
const ROUNDS: usize = 7;

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

fn main() {
    println!("CSES Restaurant Customers - Sample Benchmark");
    println!("Input:");
    println!("3");
    println!("5 8");
    println!("2 4");
    println!("3 9");
    println!("Expected output: {}", EXPECTED);

    assert_eq!(max_customers_sweep(&CUSTOMERS), EXPECTED);
    assert_eq!(max_customers_two_pointers(&CUSTOMERS), EXPECTED);

    println!("Both algorithms passed the correctness check.");

    let mut sweep_times = Vec::new();
    let mut pointer_times = Vec::new();

    for _ in 0..5 {
        black_box(max_customers_sweep(black_box(&CUSTOMERS)));
        black_box(max_customers_two_pointers(black_box(&CUSTOMERS)));
    }

    for round in 0..ROUNDS {
        if round % 2 == 0 {
            let start = Instant::now();
            for _ in 0..ITERATIONS {
                black_box(max_customers_sweep(black_box(&CUSTOMERS)));
            }
            sweep_times.push(start.elapsed());

            let start = Instant::now();
            for _ in 0..ITERATIONS {
                black_box(max_customers_two_pointers(black_box(&CUSTOMERS)));
            }
            pointer_times.push(start.elapsed());
        } else {
            let start = Instant::now();
            for _ in 0..ITERATIONS {
                black_box(max_customers_two_pointers(black_box(&CUSTOMERS)));
            }
            pointer_times.push(start.elapsed());

            let start = Instant::now();
            for _ in 0..ITERATIONS {
                black_box(max_customers_sweep(black_box(&CUSTOMERS)));
            }
            sweep_times.push(start.elapsed());
        }
    }

    let sweep_median = median(sweep_times);
    let pointer_median = median(pointer_times);

    println!("\nBenchmark results (sample input only):");
    println!("Iterations per round: {}", ITERATIONS);
    println!("Rounds: {}", ROUNDS);
    println!("Sweep Line Median: {:?}", sweep_median);
    println!("Sweep Line Average per call: {:.2} ns", sweep_median.as_nanos() as f64 / ITERATIONS as f64);
    println!("Two Pointers Median: {:?}", pointer_median);
    println!("Two Pointers Average per call: {:.2} ns", pointer_median.as_nanos() as f64 / ITERATIONS as f64);
}
