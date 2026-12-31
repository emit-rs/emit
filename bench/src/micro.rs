pub mod batcher;
pub mod ctxt;
pub mod level;
pub mod metric;
pub mod path;
pub mod platform;
pub mod props;
pub mod span;
pub mod template;
pub mod timestamp;
pub mod traceparent;
pub mod value;

use std::fmt::{self, Write as _};

use crate::Runner;

pub fn all(runner: &mut impl Runner) {
    batcher::all(runner);
    ctxt::all(runner);
    level::all(runner);
    metric::all(runner);
    path::all(runner);
    platform::all(runner);
    props::all(runner);
    span::all(runner);
    template::all(runner);
    timestamp::all(runner);
    traceparent::all(runner);
    value::all(runner);
}

fn bench_fmt(runner: &mut impl Runner, id: impl AsRef<str>, value: impl fmt::Display) {
    let mut buf = value.to_string();

    runner.bench(id, || {
        buf.clear();
        write!(buf, "{}", std::hint::black_box(&value)).unwrap();
        buf.len()
    });
}
