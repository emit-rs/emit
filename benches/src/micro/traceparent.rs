use std::hint::black_box;

use emit::{Ctxt, SpanCtxt, SpanId, TraceId, platform::thread_local_ctxt::ThreadLocalCtxt};
use emit_traceparent::{Traceparent, TraceparentCtxt};

use crate::{Runner, micro::bench_fmt};

pub fn all(runner: &mut impl Runner) {
    let text = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
    let traceparent = Traceparent::try_from_str(text).unwrap();

    runner.bench("traceparent/parse", || {
        Traceparent::try_from_str(black_box(text)).unwrap()
    });
    bench_fmt(runner, "traceparent/fmt", &traceparent);

    let ctxt = TraceparentCtxt::new(ThreadLocalCtxt::shared());
    let ids = SpanCtxt::new(
        TraceId::from_u128(1),
        SpanId::from_u64(2),
        SpanId::from_u64(3),
    );

    runner.bench("traceparent/ctxt/push_root", || {
        ctxt.open_push(black_box(&ids))
    });

    traceparent.push().call(|| {
        runner.bench("traceparent/current", Traceparent::current);
        runner.bench("traceparent/ctxt/push_child", || {
            ctxt.open_push(black_box(&ids))
        });
    });
}
