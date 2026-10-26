use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
use brute_force::{self, engine::worker::{Worker, verifier}};

pub fn criterion_benchmark(c: &mut Criterion) {
    let target = "llllllll";
    let hash = verifier::Plaintext::new(target); // No encoding for this run
    let mut worker = Worker::new(brute_force::Standard, &hash, 7, black_box(0), black_box(100_000));
    c.bench_function("worker 100_000", |b| b.iter(|| worker.run()));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);


