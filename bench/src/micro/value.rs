use std::hint::black_box;

use emit::{Level, Str, Value};

use crate::{
    Runner,
    shapes::{LONG_TEXT, SHORT_TEXT},
};

pub fn all(runner: &mut impl Runner) {
    let level = Level::Info;

    for (name, value) in [
        ("int", Value::from(42)),
        ("short_text", Value::from(SHORT_TEXT)),
        ("long_text", Value::from(LONG_TEXT)),
        ("level", Value::from_any(&level)),
    ] {
        runner.bench(format!("value/to_owned/{name}"), || {
            black_box(&value).to_owned()
        });
        runner.bench(format!("value/to_shared/{name}"), || {
            black_box(&value).to_shared()
        });

        // Cloning a shared value is what makes copying ambient context expensive
        let shared = value.to_shared();
        runner.bench(format!("value/clone_shared/{name}"), || {
            black_box(&shared).clone()
        });
    }

    let int = Value::from(42);
    runner.bench("value/cast/int", || black_box(&int).by_ref().cast::<i64>());

    let typed = Value::from_any(&level);
    runner.bench("value/cast/level", || {
        black_box(&typed).by_ref().cast::<Level>()
    });

    let text = Value::from("info");
    runner.bench("value/cast/level_from_text", || {
        black_box(&text).by_ref().cast::<Level>()
    });

    let borrowed = String::from(LONG_TEXT);
    for (name, str) in [
        ("static", Str::new(LONG_TEXT)),
        ("borrowed", Str::new_ref(&borrowed)),
        ("owned", Str::new_owned(LONG_TEXT)),
        ("shared", Str::new_shared(LONG_TEXT)),
    ] {
        runner.bench(format!("str/to_owned/{name}"), || {
            black_box(&str).to_owned()
        });
        runner.bench(format!("str/to_shared/{name}"), || {
            black_box(&str).to_shared()
        });
    }
}
