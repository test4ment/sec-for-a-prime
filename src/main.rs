use std::{
    io,
    time::{Duration, Instant},
};

use rayon::iter::{IntoParallelIterator, ParallelIterator};

fn main() {
    let mut n = String::new();
    io::stdin().read_line(&mut n).expect("io err");
    let n: usize = n
        .trim()
        .replace(" ", "")
        .replace("_", "")
        .parse()
        .unwrap_or(2);

    let tick = Instant::now();
    let res = nth_prime(n);
    let took = tick.elapsed();
    let res: String = res
        .to_string()
        .chars()
        .rev()
        .fold(String::new(), |mut acc, c| {
            if acc.len() > 0 && acc.replace(" ", "").len() % 3 == 0 {
                acc.push(' ');
            }
            acc.push(c);
            acc
        })
        .chars()
        .rev()
        .collect();

    println!("{res}");
    println!("took {}ms", took.as_micros() as f64 / 1000.0);
    let limit = Duration::from_secs(1);
    if took > limit {
        println!(
            "exceeded duration by {}ms",
            (took - limit).as_micros() as f64 / 1000.0
        )
    }
}

fn generate_base_primes(limit: usize) -> Vec<usize> {
    let mut is_prime = vec![true; limit + 1];
    let mut primes = Vec::new();
    for p in 2..=limit {
        if is_prime[p] {
            primes.push(p);
            let mut current = p * p;
            while current <= limit {
                is_prime[current] = false;
                current += p;
            }
        }
    }
    primes
}

fn nth_prime(n: usize) -> usize {
    if n == 0 {
        panic!("Prime indices usually start at 1.");
    }
    if n == 1 {
        return 2;
    }

    let n_f = n as f64;
    let limit = if n < 6 {
        15
    } else {
        (n_f * n_f.ln() + n_f * n_f.ln().ln()).ceil() as usize
    };

    let segment_size = 32 * 1024;
    let sqrt_limit = (limit as f64).sqrt() as usize;

    let base_primes = generate_base_primes(sqrt_limit);

    let num_segments = (limit - 3) / segment_size + 1;

    let segment_counts: Vec<(usize, Vec<usize>)> = (0..num_segments)
        .into_par_iter()
        .map(|seg_idx| {
            let low = 3 + seg_idx * segment_size;
            let high = std::cmp::min(low + segment_size - 1, limit);

            let mut is_prime = vec![true; high - low + 1];

            for &p in &base_primes {
                if p == 2 {
                    continue;
                }

                let mut start = ((low + p - 1) / p) * p;
                if start < p * p {
                    start = p * p;
                }
                if start % 2 == 0 {
                    start += p;
                }

                let step = 2 * p;
                let mut i = start;
                while i <= high {
                    is_prime[i - low] = false;
                    i += step;
                }
            }

            let mut local_primes = Vec::new();
            for i in low..=high {
                if i % 2 != 0 && is_prime[i - low] {
                    local_primes.push(i);
                }
            }
            (local_primes.len(), local_primes)
        })
        .collect();

    let mut total_count = 1;
    for (count, primes) in segment_counts {
        if total_count + count >= n {
            return primes[n - total_count - 1];
        }
        total_count += count;
    }

    panic!("Upper bound estimation was too low!");
}
