pub mod counts;
pub mod micro;
pub mod pipeline;
pub mod shapes;
pub mod work;

use std::time::Duration;

use criterion::{BatchSize, Criterion};

pub trait Runner {
    fn bench<O>(&mut self, id: impl AsRef<str>, routine: impl FnMut() -> O);

    fn bench_with_setup<I, O>(
        &mut self,
        id: impl AsRef<str>,
        setup: impl FnMut() -> I,
        routine: impl FnMut(I) -> O,
    );
}

impl Runner for Criterion {
    fn bench<O>(&mut self, id: impl AsRef<str>, mut routine: impl FnMut() -> O) {
        self.bench_function(id.as_ref(), |b| b.iter(&mut routine));
    }

    fn bench_with_setup<I, O>(
        &mut self,
        id: impl AsRef<str>,
        mut setup: impl FnMut() -> I,
        mut routine: impl FnMut(I) -> O,
    ) {
        self.bench_function(id.as_ref(), |b| {
            b.iter_batched(&mut setup, &mut routine, BatchSize::SmallInput)
        });
    }
}

pub fn criterion() -> Criterion {
    Criterion::default()
        .warm_up_time(Duration::from_millis(300))
        .measurement_time(Duration::from_secs(1))
        .sample_size(50)
        .noise_threshold(0.05)
        .configure_from_args()
}
