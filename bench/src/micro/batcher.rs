use std::hint::black_box;

use crate::Runner;

const CAPACITY: usize = 1024;

pub fn all(runner: &mut impl Runner) {
    // There's nothing processing the channel here, so this includes the cost of
    // truncating it each time it fills up
    let (sender, _receiver) = emit_batcher::bounded::<Vec<u64>>(CAPACITY);

    // Fill the channel once upfront so its buffer doesn't need to grow
    for i in 0..CAPACITY {
        sender.send(i as u64);
    }

    runner.bench("batcher/send", || sender.send(black_box(1)));
}
