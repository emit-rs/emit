use std::{
    fmt,
    future::{self, Future},
    hint::black_box,
    pin::pin,
    task::{Context, Poll, Waker},
};

use emit::{Frame, Level, SpanId, TraceId};
use emit_traceparent::{TraceFlags, Traceparent};

use super::{bench_pipeline, rt};
use crate::{
    Runner,
    shapes::{Input, KEYS, Values, prop_list},
    with_shapes,
};

pub fn all(runner: &mut impl Runner) {
    static_rt::all(runner);
    ambient_rt::all(runner);
    traceparent_rt::all(runner);

    // Spans in traces with an existing sampling decision
    for (name, flags, events) in [
        ("in_sampled", TraceFlags::SAMPLED, 1),
        ("in_unsampled", TraceFlags::EMPTY, 0),
    ] {
        let traceparent =
            Traceparent::new(TraceId::from_u128(0x4bf9), SpanId::from_u64(0x00f0), flags);

        traceparent.push().call(|| {
            traceparent_rt::in_trace(runner, name, events);
        });
    }
}

macro_rules! define_shapes {
    ({ $rt:expr } $i:ident $($shape:ident ($tpl:tt) { $($k:ident: $v:expr,)* })*) => {
        $(
            mod $shape {
                use super::*;

                #[inline(never)]
                #[emit::info_span(rt: $rt, $tpl, $($k: $v,)*)]
                pub fn on($i: &Input) {
                    black_box($i);
                }

                #[inline(never)]
                #[emit::debug_span(rt: $rt, $tpl, $($k: $v,)*)]
                pub fn off($i: &Input) {
                    black_box($i);
                }
            }
        )*

        fn shapes(runner: &mut impl Runner, prefix: &str) {
            let input = Input::new();

            $(
                let shape = stringify!($shape);

                bench_pipeline(runner, format!("{prefix}/{shape}/on"), 1, || $shape::on(black_box(&input)));
                bench_pipeline(runner, format!("{prefix}/{shape}/off"), 0, || $shape::off(black_box(&input)));
            )*
        }
    };
}

// Specific span features that don't need to be measured over every shape
macro_rules! define_variants {
    ($rt:expr, $span:ident, $lvl:expr) => {
        use super::*;

        // Properties on the span, but not in its ambient context
        #[inline(never)]
        #[emit::$span(rt: $rt, evt_props: emit::props! { user_id: i.int, region: i.short, ratio: i.float, cache_hit: i.flag, attempt: i.uint }, "run")]
        pub fn evt5(i: &Input) {
            black_box(i);
        }

        #[inline(never)]
        #[emit::$span(rt: $rt, ok_lvl: $lvl, err_lvl: $lvl, "run {user_id}", user_id: i.int)]
        pub fn result(i: &Input, r: Result<(), fmt::Error>) -> Result<(), fmt::Error> {
            black_box(i);
            r
        }

        #[inline(never)]
        #[emit::$span(rt: $rt, "run {user_id}", user_id: i.int, region: i.short, ratio: i.float)]
        pub async fn async_p3(i: &Input) {
            black_box(i);
        }

        #[inline(never)]
        #[emit::$span(rt: $rt, "run {user_id}", user_id: i.int, region: i.short, ratio: i.float)]
        pub async fn async_yield_p3(i: &Input) {
            yield_now().await;
            black_box(i);
        }

        #[inline(never)]
        #[emit::$span(rt: $rt, "outer {tenant}", tenant: i.int, host: i.short)]
        pub fn nested3(i: &Input) {
            nested3_middle(i)
        }

        #[inline(never)]
        #[emit::$span(rt: $rt, "middle {user_id}", user_id: i.int, region: i.short)]
        fn nested3_middle(i: &Input) {
            nested3_inner(i)
        }

        #[inline(never)]
        #[emit::$span(rt: $rt, "inner {order_id}", order_id: i.int, attempt: i.uint)]
        fn nested3_inner(i: &Input) {
            black_box(i);
        }
    };
}

macro_rules! define_runtime {
    ($module:ident, $name:literal, $rt:expr) => {
        mod $module {
            use super::*;

            with_shapes!(i, define_shapes! { $rt });

            mod on {
                define_variants!($rt, info_span, Level::Info);
            }

            mod off {
                define_variants!($rt, debug_span, Level::Debug);
            }

            #[inline(never)]
            #[emit::span(rt: $rt, "run {user_id}", user_id: i.int, region: i.short, ratio: i.float)]
            fn unleveled(i: &Input) {
                black_box(i);
            }

            #[inline(never)]
            #[emit::info_span(rt: $rt, when: emit::filter::from_fn(|_| false), "run {user_id}", user_id: i.int, region: i.short, ratio: i.float)]
            fn when_off(i: &Input) {
                black_box(i);
            }

            #[inline(never)]
            #[emit::info_span(rt: $rt, when: emit::filter::from_fn_with_pre_fn(|_| false, |_| Some(false)), "run {user_id}", user_id: i.int, region: i.short, ratio: i.float)]
            fn when_off_pre(i: &Input) {
                black_box(i);
            }

            #[inline(never)]
            #[emit::info_span(rt: $rt, "parent {request_id}", request_id: i.int, topic: i.short, lag: i.uint)]
            fn in_span(i: &Input, f: impl FnOnce()) {
                black_box(i);
                f()
            }

            pub fn all(runner: &mut impl Runner) {
                let prefix = concat!("span/", $name);
                let input = Input::new();

                shapes(runner, prefix);

                bench_pipeline(runner, format!("{prefix}/p3/unleveled"), 1, || unleveled(black_box(&input)));
                bench_pipeline(runner, format!("{prefix}/p3/when_off"), 0, || when_off(black_box(&input)));
                bench_pipeline(runner, format!("{prefix}/p3/when_off_pre"), 0, || when_off_pre(black_box(&input)));

                bench_pipeline(runner, format!("{prefix}/evt5/on"), 1, || on::evt5(black_box(&input)));
                bench_pipeline(runner, format!("{prefix}/evt5/off"), 0, || off::evt5(black_box(&input)));

                bench_pipeline(runner, format!("{prefix}/result/on"), 1, || on::result(black_box(&input), black_box(Ok(()))));
                bench_pipeline(runner, format!("{prefix}/result/on_err"), 1, || on::result(black_box(&input), black_box(Err(fmt::Error))));
                bench_pipeline(runner, format!("{prefix}/result/off"), 0, || off::result(black_box(&input), black_box(Ok(()))));

                bench_pipeline(runner, format!("{prefix}/nested3/on"), 3, || on::nested3(black_box(&input)));
                bench_pipeline(runner, format!("{prefix}/nested3/off"), 0, || off::nested3(black_box(&input)));

                bench_pipeline(runner, format!("{prefix}/async_p3/on"), 1, || block_on(on::async_p3(black_box(&input))));
                bench_pipeline(runner, format!("{prefix}/async_p3/off"), 0, || block_on(off::async_p3(black_box(&input))));
                bench_pipeline(runner, format!("{prefix}/async_yield_p3/on"), 1, || block_on(on::async_yield_p3(black_box(&input))));
                bench_pipeline(runner, format!("{prefix}/async_yield_p3/off"), 0, || block_on(off::async_yield_p3(black_box(&input))));

                in_span(&input, || in_ctxt(runner, "in_span"));

                Frame::push(($rt).ctxt(), prop_list(&KEYS[64..72], Values::Int))
                    .call(|| in_ctxt(runner, "in_ctxt8"));
            }

            fn in_ctxt(runner: &mut impl Runner, ctxt: &str) {
                let prefix = concat!("span/", $name);
                let input = Input::new();

                bench_pipeline(runner, format!("{prefix}/{ctxt}/p0/on"), 1, || p0::on(black_box(&input)));
                bench_pipeline(runner, format!("{prefix}/{ctxt}/p0/off"), 0, || p0::off(black_box(&input)));
                bench_pipeline(runner, format!("{prefix}/{ctxt}/p3/on"), 1, || p3::on(black_box(&input)));
                bench_pipeline(runner, format!("{prefix}/{ctxt}/p3/off"), 0, || p3::off(black_box(&input)));
            }

            // Only relevant to `traceparent_rt`
            #[allow(dead_code)]
            pub fn in_trace(runner: &mut impl Runner, trace: &str, events: u64) {
                let prefix = concat!("span/", $name);
                let input = Input::new();

                bench_pipeline(runner, format!("{prefix}/{trace}/p0/on"), events, || p0::on(black_box(&input)));
                bench_pipeline(runner, format!("{prefix}/{trace}/p3/on"), events, || p3::on(black_box(&input)));
                bench_pipeline(runner, format!("{prefix}/{trace}/nested3/on"), events * 3, || on::nested3(black_box(&input)));
            }
        }
    };
}

define_runtime!(static_rt, "static", rt::STATIC);
define_runtime!(ambient_rt, "ambient", rt::ambient());
define_runtime!(traceparent_rt, "tp", rt::traceparent());

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());

    loop {
        if let Poll::Ready(output) = fut.as_mut().poll(&mut cx) {
            return output;
        }
    }
}

fn yield_now() -> impl Future<Output = ()> {
    let mut yielded = false;

    future::poll_fn(move |_| {
        if yielded {
            Poll::Ready(())
        } else {
            yielded = true;
            Poll::Pending
        }
    })
}
