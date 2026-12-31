use emit::{
    Clock, Rng, SpanCtxt,
    platform::{rand_rng::RandRng, system_clock::SystemClock},
};

use crate::Runner;

pub fn all(runner: &mut impl Runner) {
    let clock = SystemClock::new();
    runner.bench("platform/clock_now", || clock.now());

    let rng = RandRng::new();
    runner.bench("platform/rng_u64", || rng.gen_u64());
    runner.bench("platform/rng_u128", || rng.gen_u128());

    runner.bench("platform/span_ctxt_root", || SpanCtxt::new_root(&rng));

    let parent = SpanCtxt::new_root(&rng);
    runner.bench("platform/span_ctxt_child", || parent.new_child(&rng));
}
