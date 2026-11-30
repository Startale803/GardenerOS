#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

const COUNT: usize = 20;

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("=== Custom App: Fibonacci Sequence (first {} terms) ===", COUNT);
    let mut a: u64 = 0;
    let mut b: u64 = 1;
    let mut sum: u64 = 0;
    for i in 0..COUNT {
        let val = if i == 0 {
            a
        } else if i == 1 {
            b
        } else {
            let next = a + b;
            a = b;
            b = next;
            next
        };
        sum += val;
        if i % 5 == 4 || i == 0 {
            println!("fib({}) = {}", i, val);
        }
    }
    println!("Sum of first {} Fibonacci numbers = {}", COUNT, sum);
    println!("Custom app 03fibonacci OK!");
    0
}
