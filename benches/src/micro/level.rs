use std::hint::black_box;

use emit::{
    Empty, Event, Filter, Level, Path, Props, Template,
    level::{MinLevelPathMap, min_filter},
    well_known::KEY_LVL,
};

use crate::Runner;

pub fn all(runner: &mut impl Runner) {
    for input in ["info", "INFORMATION", "not a level"] {
        runner.bench(format!("level/parse/{input}"), || {
            Level::try_from_str(black_box(input))
        });
    }

    min_level(runner);
    min_level_path_map(runner);
}

fn evt<P: Props>(mdl: &'static str, props: P) -> Event<'static, P> {
    Event::new(
        Path::new_raw(mdl),
        Template::literal("an event"),
        Empty,
        props,
    )
}

fn min_level(runner: &mut impl Runner) {
    let filter = min_filter(Level::Info);

    let typed = evt("app", (KEY_LVL, Level::Debug));
    runner.bench("level/min_filter/typed", || {
        filter.matches(black_box(&typed))
    });

    let text = evt("app", (KEY_LVL, "debug"));
    runner.bench("level/min_filter/text", || filter.matches(black_box(&text)));

    let missing = evt("app", ("user_id", 1));
    runner.bench("level/min_filter/missing", || {
        filter.matches(black_box(&missing))
    });
}

fn min_level_path_map(runner: &mut impl Runner) {
    for size in [1, 16, 128] {
        let mut filter = MinLevelPathMap::new();
        filter.default_min_level(Level::Warn);
        filter.min_level(Path::new_raw("app::http"), Level::Info);

        for i in 1..size {
            filter.min_level(
                Path::new_owned_raw(format!("dependency_{i}::module_{}", i % 4)),
                Level::Error,
            );
        }

        for (name, mdl) in [
            ("exact", "app::http"),
            ("child", "app::http::routes::users::create"),
            ("missing", "other::module"),
        ] {
            let evt = evt(mdl, (KEY_LVL, Level::Info));

            runner.bench(format!("level/path_map/paths={size}/{name}"), || {
                filter.matches(black_box(&evt))
            });
        }
    }
}
