use std::hint::black_box;

use emit::{
    Ctxt, Empty, Frame, Props, SpanCtxt, SpanId, Str, TraceId, ctxt::ErasedCtxt,
    platform::thread_local_ctxt::ThreadLocalCtxt,
};

use crate::{
    Runner,
    shapes::{KEYS, MISSING_KEYS, Values, prop_list},
};

const CTXT: ThreadLocalCtxt = ThreadLocalCtxt::shared();

pub fn all(runner: &mut impl Runner) {
    push(runner);
    push_shadowed(runner);
    push_nested(runner);
    lookup(runner);
    swap(runner);
}

fn push(runner: &mut impl Runner) {
    for n in [0, 8, 32, 64] {
        with_ctxt(n, || {
            runner.bench(format!("ctxt/push/n={n}/k=0"), || CTXT.open_push(Empty));

            for k in [1, 4, 16] {
                let props = prop_list(&KEYS[64..64 + k], Values::Int);

                runner.bench(format!("ctxt/push/n={n}/k={k}"), || {
                    CTXT.open_push(black_box(&props))
                });
            }

            let ids = SpanCtxt::new(
                TraceId::from_u128(1),
                SpanId::from_u64(2),
                SpanId::from_u64(3),
            );

            runner.bench(format!("ctxt/push/n={n}/ids"), || {
                CTXT.open_push(black_box(&ids))
            });
        });
    }

    let long_text = prop_list(&KEYS[64..68], Values::LongText);
    runner.bench("ctxt/push/n=0/k=4/long_text", || {
        CTXT.open_push(black_box(&long_text))
    });

    let root = prop_list(&KEYS[64..68], Values::Int);
    with_ctxt(32, || {
        runner.bench("ctxt/root/n=32/k=4", || CTXT.open_root(black_box(&root)));
    });
}

// Pushing properties that are already in the context
fn push_shadowed(runner: &mut impl Runner) {
    with_ctxt(16, || {
        for shadowed in [1, 4] {
            // The first `shadowed` keys are in the context already, the rest aren't
            let keys = KEYS[..shadowed]
                .iter()
                .chain(&KEYS[64..68 - shadowed])
                .copied()
                .collect::<Vec<_>>();
            let props = prop_list(&keys, Values::Int);

            runner.bench(format!("ctxt/push_shadowed/n=16/k=4/{shadowed}"), || {
                CTXT.open_push(black_box(&props))
            });
        }
    });
}

// Pushing onto a context that was itself built up by a number of pushes
fn push_nested(runner: &mut impl Runner) {
    let props = prop_list(&KEYS[64..65], Values::Int);

    for depth in [1, 4, 7, 8, 16] {
        with_nested_ctxt(depth, || {
            runner.bench(format!("ctxt/push_nested/depth={depth}"), || {
                CTXT.open_push(black_box(&props))
            });
        });
    }
}

fn lookup(runner: &mut impl Runner) {
    // The context is borrowed outside of each case, so these don't include the cost of accessing it
    for n in [0, 1, 8, 32, 64] {
        with_ctxt(n, || {
            CTXT.with_current(|props| lookup_props(runner, &format!("n={n}"), n, props));
        });
    }

    for depth in [4, 8, 16] {
        with_nested_ctxt(depth, || {
            CTXT.with_current(|props| {
                lookup_props(runner, &format!("depth={depth}"), depth, props)
            });
        });
    }

    // Type-erased contexts wrap their properties, which need to forward to the original implementation
    let erased: &dyn ErasedCtxt = &CTXT;
    with_ctxt(8, || {
        erased.with_current(|props| lookup_props(runner, "erased/n=8", 8, props));
    });
}

fn lookup_props(runner: &mut impl Runner, id: &str, n: usize, props: &impl Props) {
    if n > 0 {
        runner.bench(format!("ctxt/get_first/{id}"), || {
            props.get(black_box(KEYS[0])).is_some()
        });
        runner.bench(format!("ctxt/get_last/{id}"), || {
            props.get(black_box(KEYS[n - 1])).is_some()
        });
    }

    // Cycle through a few keys, because some may be cheaper to rule out than others
    let mut missing = MISSING_KEYS.iter().cycle();
    runner.bench(format!("ctxt/get_missing/{id}"), || {
        props.get(black_box(*missing.next().unwrap())).is_some()
    });

    runner.bench(format!("ctxt/for_each/{id}"), || {
        props.for_each(|k, v| {
            black_box((k, v));
            std::ops::ControlFlow::Continue(())
        })
    });
}

fn swap(runner: &mut impl Runner) {
    // The shared context is special-cased to avoid needing to find its storage
    let isolated = ThreadLocalCtxt::new();

    for (name, ctxt) in [("shared", CTXT), ("isolated", isolated)] {
        runner.bench(format!("ctxt/with_current/{name}"), || {
            ctxt.with_current(|props| {
                black_box(props);
            })
        });

        let mut frame = ctxt.open_push(prop_list(&KEYS[..4], Values::Int));
        runner.bench(format!("ctxt/enter_exit/{name}"), || {
            ctxt.enter(&mut frame);
            ctxt.exit(&mut frame);
        });
    }
}

/**
Call `f` with `n` properties in the ambient context, pushed by a single frame.
*/
fn with_ctxt(n: usize, f: impl FnOnce()) {
    Frame::push(CTXT, prop_list(&KEYS[..n], Values::Int)).call(f)
}

/**
Call `f` with `depth` properties in the ambient context, each pushed by their own frame.
*/
fn with_nested_ctxt(depth: usize, f: impl FnOnce()) {
    fn push(keys: &[&'static str], f: Box<dyn FnOnce() + '_>) {
        match keys {
            [] => f(),
            [key, rest @ ..] => Frame::push(CTXT, (Str::new(key), 1)).call(|| push(rest, f)),
        }
    }

    push(&KEYS[..depth], Box::new(f))
}
