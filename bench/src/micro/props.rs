use std::{
    collections::{BTreeMap, HashMap},
    hint::black_box,
    ops::ControlFlow,
};

use emit::{Props, Str, Value, props::OwnedProps};

use crate::{
    Runner,
    shapes::{KEYS, MISSING_KEYS, PropList, SIZES, Values, prop_list},
};

pub fn all(runner: &mut impl Runner) {
    collect(runner);
    clone(runner);
    dedup(runner);
    macro_props(runner);

    for n in SIZES {
        let props = prop_list(&KEYS[..n], Values::Int);

        read(runner, "list", n, &props);
        read(
            runner,
            "hash_map",
            n,
            &props.collect::<HashMap<Str, Value>>(),
        );
        read(
            runner,
            "btree_map",
            n,
            &props.collect::<BTreeMap<Str, Value>>(),
        );
        read(runner, "owned", n, &OwnedProps::collect_owned(&props));
    }
}

fn collect(runner: &mut impl Runner) {
    fn collect_into(runner: &mut impl Runner, id: &str, props: &PropList) {
        runner.bench(format!("props/collect/hash_map/{id}"), || {
            black_box(props).collect::<HashMap<Str, Value>>()
        });
        runner.bench(format!("props/collect/btree_map/{id}"), || {
            black_box(props).collect::<BTreeMap<Str, Value>>()
        });
        runner.bench(format!("props/collect/owned/{id}"), || {
            OwnedProps::collect_owned(black_box(props))
        });
        runner.bench(format!("props/collect/shared/{id}"), || {
            OwnedProps::collect_shared(black_box(props))
        });
    }

    for n in SIZES {
        collect_into(
            runner,
            &format!("int/{n}"),
            &prop_list(&KEYS[..n], Values::Int),
        );
    }

    // The type of value matters less as the number of them grows, so just look at one size
    for values in Values::ALL {
        if !matches!(values, Values::Int) {
            collect_into(
                runner,
                &format!("{}/16", values.name()),
                &prop_list(&KEYS[..16], values),
            );
        }
    }
}

fn clone(runner: &mut impl Runner) {
    let props = prop_list(&KEYS[..16], Values::Mixed);

    let owned = OwnedProps::collect_owned(&props);
    let shared = OwnedProps::collect_shared(&props);

    runner.bench("props/clone/owned/16", || black_box(&owned).clone());
    runner.bench("props/clone/shared/16", || black_box(&shared).clone());
    runner.bench("props/to_shared/owned/16", || black_box(&owned).to_shared());
    runner.bench("props/to_shared/shared/16", || {
        black_box(&shared).to_shared()
    });
}

fn dedup(runner: &mut impl Runner) {
    // Up to 16 properties are de-duplicated without allocating
    for n in [4, 16, 17, 64] {
        let props = prop_list(&KEYS[..n], Values::Int);

        runner.bench(format!("props/dedup/unique/{n}"), || {
            visit(black_box(&props).dedup())
        });
    }

    for n in [4, 16, 64] {
        let half = prop_list(&KEYS[..n / 2], Values::Int);
        let props = (&half).and_props(&half);

        runner.bench(format!("props/dedup/duplicated/{n}"), || {
            visit(black_box(&props).dedup())
        });
    }
}

// The kind of props produced by macros
fn macro_props(runner: &mut impl Runner) {
    let props = emit::props! {
        user_id: 1,
        region: "some text",
        ratio: 1.5,
        cache_hit: true,
        attempt: 3,
    };

    read_keys(runner, "macro", 5, "attempt", "user_id", &props);
}

fn read(runner: &mut impl Runner, name: &str, n: usize, props: &impl Props) {
    read_keys(runner, name, n, KEYS[0], KEYS[n - 1], props);
}

fn read_keys(
    runner: &mut impl Runner,
    name: &str,
    n: usize,
    first: &'static str,
    last: &'static str,
    props: &impl Props,
) {
    runner.bench(format!("props/get_first/{name}/{n}"), || {
        black_box(props).get(black_box(first)).is_some()
    });
    runner.bench(format!("props/get_last/{name}/{n}"), || {
        black_box(props).get(black_box(last)).is_some()
    });

    let mut missing = MISSING_KEYS.iter().cycle();
    runner.bench(format!("props/get_missing/{name}/{n}"), || {
        black_box(props)
            .get(black_box(*missing.next().unwrap()))
            .is_some()
    });

    runner.bench(format!("props/for_each/{name}/{n}"), || {
        visit(black_box(props))
    });
}

fn visit(props: &(impl Props + ?Sized)) -> ControlFlow<()> {
    props.for_each(|k, v| {
        black_box((k, v));

        ControlFlow::Continue(())
    })
}
