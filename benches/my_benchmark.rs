use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rust_test_demo::add;

fn bench_add(c: &mut Criterion) {
    c.bench_function("add 1+2", |b| {
        b.iter(|| add(black_box(1), black_box(2)))
    });
}

criterion_group!(benches, bench_add);
criterion_main!(benches);
