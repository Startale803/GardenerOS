#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::getpid;

#[unsafe(no_mangle)]
pub fn main() -> i32 {
    println!("Hello, world from user mode program! pid={}", getpid());
    0
}
