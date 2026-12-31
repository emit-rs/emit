pub mod event;
pub mod rt;
pub mod span;

use crate::{Runner, work::expect_events};

pub fn all(runner: &mut impl Runner) {
    event::all(runner);
    span::all(runner);
}

#[track_caller]
fn bench_pipeline<O>(
    runner: &mut impl Runner,
    id: String,
    events: u64,
    mut routine: impl FnMut() -> O,
) {
    expect_events(&id, events, &mut routine);
    runner.bench(id, routine);
}
