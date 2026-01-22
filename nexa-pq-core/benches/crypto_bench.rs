use criterion::{black_box, criterion_group, criterion_main, Criterion};
use nexa_pq_core::{KyberKeypair, DilithiumKeypair};

fn bench_kyber(c: &mut Criterion) {
    let keys = KyberKeypair::generate();
    let (ct, _) = keys.encapsulate().unwrap();

    c.bench_function("kyber_generate", |b| b.iter(|| KyberKeypair::generate()));
    c.bench_function("kyber_encapsulate", |b| b.iter(|| keys.encapsulate()));
    c.bench_function("kyber_decapsulate", |b| b.iter(|| keys.decapsulate(black_box(&ct))));
}

fn bench_dilithium(c: &mut Criterion) {
    let keys = DilithiumKeypair::generate();
    let msg = b"Nexu-PQ benchmarking message";

    c.bench_function("dilithium_generate", |b| b.iter(|| DilithiumKeypair::generate()));
    c.bench_function("dilithium_sign", |b| b.iter(|| keys.sign(black_box(msg))));
    let sig = keys.sign(msg);
    c.bench_function("dilithium_verify", |b| b.iter(|| keys.verify(black_box(msg), black_box(&sig))));
}

criterion_group!(benches, bench_kyber, bench_dilithium);
criterion_main!(benches);
