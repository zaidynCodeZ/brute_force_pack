use brute_force::*;
use crate::engine::worker::verifier;
//use hex_literal::hex;

use std::time::Instant;

fn main() {
    // Quick example to generate the word "graphed"
    let target = "llllllll";
    let hash = verifier::Plaintext::new(target); // No encoding for this run

    let mut engine = engine::Engine::build(hash, Standard, 7);

    let start = Instant::now();
    let r = engine.run();
    if let Some(result) = r {
        println!("{} found in {:?}", result, start.elapsed());
    } else {
        println!("Target not found in {:?}", start.elapsed());
    }
}