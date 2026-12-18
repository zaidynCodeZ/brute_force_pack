use brute_force::*;
use crate::engine::worker::verifier;
//use hex_literal::hex;

use std::time::Instant;

fn main() {
    // Quick example to find the word "hashd"
    let target = "23777890fa77b137063093cbffea47ecb0345a0c137bdb30b7864edfa041e8ce";
    let hash = verifier::SHA256::new(target).unwrap();

    let mut engine = engine::Engine::build(hash, Standard, 5);

    let start = Instant::now();
    let r = engine.run();
    if let Some(result) = r {
        let s = u64_to_string(result);
        println!("{} found in {:?}", s, start.elapsed());
    } else {
        println!("Target not found in {:?}", start.elapsed());
    }
}