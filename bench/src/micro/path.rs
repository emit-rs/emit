use std::hint::black_box;

use emit::{Path, path::is_valid_path};

use crate::Runner;

pub fn all(runner: &mut impl Runner) {
    let child = Path::new_raw("app::http::routes::users");

    for (name, parent) in [
        ("equal", "app::http::routes::users"),
        ("child", "app::http"),
        // Shares a textual prefix, but isn't a parent
        ("partial_segment", "app::ht"),
        ("unrelated", "dependency"),
        ("longer", "app::http::routes::users::create"),
    ] {
        let parent = Path::new_raw(parent);

        runner.bench(format!("path/is_child_of/{name}"), || {
            black_box(&child).is_child_of(black_box(&parent))
        });
    }

    runner.bench("path/segments", || black_box(&child).segments().count());

    for (name, path) in [
        ("short", "app"),
        ("long", "app::http::routes::users::create"),
    ] {
        runner.bench(format!("path/is_valid/{name}"), || {
            is_valid_path(black_box(path))
        });
    }
}
