use criterion::{black_box, criterion_group, criterion_main, Criterion};
use reaction::prelude::*;
use reaction::state::keyboard::KeyboardState;

fn criterion_benchmark(c: &mut Criterion) {
    let mut kb = KeyboardState::new();
    kb.press(KeyCode::KeyA, 0.0, 1);

    c.bench_function("keyboard_is_down", |b| {
        b.iter(|| black_box(kb.is_down(black_box(KeyCode::KeyA))))
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
