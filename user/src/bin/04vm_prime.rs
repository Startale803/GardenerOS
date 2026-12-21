#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::yield_;

const LIMIT: usize = 2000;

fn is_prime(n: usize) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

#[unsafe(no_mangle)]
fn main() -> i32 {
    let mut count: usize = 0;
    let mut sum: usize = 0;
    println!(
        "[vm_prime] entry={:#x}, stack_var={:#x}",
        main as *const () as usize,
        &sum as *const usize as usize
    );
    for n in 2..=LIMIT {
        if is_prime(n) {
            count += 1;
            sum += n;
        }
        if n % 500 == 0 {
            yield_();
        }
    }
    println!("[vm_prime] primes <= {}: count={}, sum={}", LIMIT, count, sum);
    println!("Test vm_prime OK!");
    0
}
