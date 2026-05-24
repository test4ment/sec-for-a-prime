use std::{
    io,
    time::{Duration, Instant},
};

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

fn sieve(lt_n: u64) -> usize {
    let mut A = vec![true; (lt_n - 1) as usize];
    // println!("{}", lt_n.isqrt());
    for i in 2..=(1 + lt_n.isqrt() as usize) {
        // println!("i {}", i);
        if A[i - 2] {
            for j in (i.pow(2)..=(lt_n as usize)).step_by(i) {
                A[j - 2] = false;
                // println!("j {}", j);
            }
        }
    }

    return A.into_iter().rposition(|i| i).unwrap() + 2;
    // return A
    //     .iter()
    //     .enumerate()
    //     .filter(|i| *i.1)
    //     .map(|(i, _)| i + 2)
    //     .collect();
}

fn is_prime(n: u64) -> bool {
    if n <= 2 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }
    for i in (3..=n.isqrt()).step_by(2) {
        if n % i == 0 {
            return false;
        };
    }
    return true;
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

    let total_odds = (limit - 3) / 2 + 1;
    let num_chunks = (total_odds + 63) / 64;

    let mut sieve = vec![0u64; num_chunks];

    let mut count = 1;

    let limit_bits = total_odds;

    for i in 0..limit_bits {
        let chunk_idx = i / 64;
        let bit_idx = i % 64;

        if (sieve[chunk_idx] & (1 << bit_idx)) == 0 {
            let p = 2 * i + 3;
            count += 1;
            if count == n {
                return p;
            }

            if let Some(p_squared) = p.checked_mul(p) {
                if p_squared <= limit {
                    let mut start_bit = (p_squared - 3) / 2;

                    while start_bit < limit_bits {
                        sieve[start_bit / 64] |= 1 << (start_bit % 64);
                        start_bit += p;
                    }
                }
            }
        }
    }

    panic!("Upper bound estimation was too low!");
}
