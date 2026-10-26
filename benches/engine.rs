use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
use brute_force::{self, engine::{self, worker::verifier}};

pub fn criterion_benchmark(c: &mut Criterion) {
    let target = "llllllll";
    let hash = verifier::Plaintext::new(target); // No encoding for this run
    let mut engine = engine::Engine::build(hash, brute_force::Standard, 6);
    c.bench_function("engine standard6", |b| b.iter(|| engine.run()));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);