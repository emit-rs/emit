use std::hint::black_box;

use emit::Frame;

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
}

macro_rules! define_shapes {
    ({ $rt:expr } $i:ident $($shape:ident ($tpl:tt) { $($k:ident: $v:expr,)* })*) => {
        $(
            mod $shape {
                use super::*;

                #[inline(never)]
                pub fn on($i: &Input) {
                    let _ = $i;
                    emit::info!(rt: $rt, $tpl, $($k: $v,)*);
                }

                #[inline(never)]
                pub fn off($i: &Input) {
                    let _ = $i;
                    emit::debug!(rt: $rt, $tpl, $($k: $v,)*);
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

macro_rules! define_runtime {
    ($module:ident, $name:literal, $rt:expr) => {
        mod $module {
            use super::*;

            with_shapes!(i, define_shapes! { $rt });

            #[inline(never)]
            fn unleveled(i: &Input) {
                emit::emit!(rt: $rt, "run {user_id}", user_id: i.int, region: i.short, ratio: i.float);
            }

            #[inline(never)]
            fn when_off(i: &Input) {
                emit::info!(rt: $rt, when: emit::filter::from_fn(|_| false), "run {user_id}", user_id: i.int, region: i.short, ratio: i.float);
            }

            #[inline(never)]
            fn when_off_pre(i: &Input) {
                emit::info!(rt: $rt, when: emit::filter::from_fn_with_pre_fn(|_| false, |_| Some(false)), "run {user_id}", user_id: i.int, region: i.short, ratio: i.float);
            }

            pub fn all(runner: &mut impl Runner) {
                let input = Input::new();

                shapes(runner, concat!("event/", $name));

                bench_pipeline(runner, concat!("event/", $name, "/p3/unleveled").into(), 1, || unleveled(black_box(&input)));
                bench_pipeline(runner, concat!("event/", $name, "/p3/when_off").into(), 0, || when_off(black_box(&input)));
                bench_pipeline(runner, concat!("event/", $name, "/p3/when_off_pre").into(), 0, || when_off_pre(black_box(&input)));

                // Events that pick up properties from the ambient context
                Frame::push(($rt).ctxt(), prop_list(&KEYS[64..72], Values::Int)).call(|| {
                    bench_pipeline(runner, concat!("event/", $name, "/in_ctxt8/p3/on").into(), 1, || p3::on(black_box(&input)));
                    bench_pipeline(runner, concat!("event/", $name, "/in_ctxt8/p3/off").into(), 0, || p3::off(black_box(&input)));
                    bench_pipeline(runner, concat!("event/", $name, "/in_ctxt8/p3/unleveled").into(), 1, || unleveled(black_box(&input)));
                });
            }
        }
    };
}

define_runtime!(static_rt, "static", rt::STATIC);
define_runtime!(ambient_rt, "ambient", rt::ambient());
define_runtime!(traceparent_rt, "tp", rt::traceparent());
