use std::hint::black_box;

use emit::Timestamp;

use crate::{Runner, micro::bench_fmt};

pub fn all(runner: &mut impl Runner) {
    for (name, text) in [
        ("secs", "2024-02-29T12:34:56Z"),
        ("millis", "2024-02-29T12:34:56.123Z"),
        ("nanos", "2024-02-29T12:34:56.123456789Z"),
    ] {
        runner.bench(format!("timestamp/parse/{name}"), || {
            Timestamp::try_from_str(black_box(text)).unwrap()
        });
    }

    let ts = Timestamp::try_from_str("2024-02-29T12:34:56.123456789Z").unwrap();
    bench_fmt(runner, "timestamp/fmt", ts);

    runner.bench("timestamp/to_parts", || black_box(ts).to_parts());

    let parts = ts.to_parts();
    runner.bench("timestamp/from_parts", || {
        Timestamp::from_parts(black_box(parts)).unwrap()
    });
}
