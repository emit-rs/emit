use std::hint::black_box;

use emit::{SpanId, SpanLinkSet, TraceId, span::SpanLink};

use crate::{Runner, micro::bench_fmt};

pub fn all(runner: &mut impl Runner) {
    let link = link(1);

    let trace_id = link.trace_id().to_string();
    runner.bench("span/trace_id/parse", || {
        TraceId::try_from_hex_slice(black_box(trace_id.as_bytes())).unwrap()
    });
    bench_fmt(runner, "span/trace_id/fmt", link.trace_id());

    let span_id = link.span_id().to_string();
    runner.bench("span/span_id/parse", || {
        SpanId::try_from_hex_slice(black_box(span_id.as_bytes())).unwrap()
    });
    bench_fmt(runner, "span/span_id/fmt", link.span_id());

    for size in [1, 8, 64] {
        let set = (1..=size).map(self::link).collect::<SpanLinkSet>();
        assert_eq!(size as usize, set.len());

        let text = set.to_string();

        runner.bench(format!("span/link_set/parse/{size}"), || {
            SpanLinkSet::try_from_str(black_box(&text)).unwrap()
        });
        bench_fmt(runner, format!("span/link_set/fmt/{size}"), &set);
        runner.bench(format!("span/link_set/clone/{size}"), || {
            black_box(&set).clone()
        });
    }
}

fn link(i: u64) -> SpanLink {
    // Spread ids out over their full range, without needing them to be random
    let span_id = i.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let trace_id = (span_id as u128) << 64 | i as u128;

    SpanLink::new(
        TraceId::from_u128(trace_id).unwrap(),
        SpanId::from_u64(span_id).unwrap(),
    )
}
