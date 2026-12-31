use std::{
    hash::{DefaultHasher, Hash, Hasher},
    hint::black_box,
};

use emit::{Template, template::Part};

use crate::{Runner, micro::bench_fmt};

const LITERAL: Template<'static> = Template::literal("an event with no properties");

static HOLES: [Part<'static>; 6] = [
    Part::text("user "),
    Part::hole("user_id"),
    Part::text(" in "),
    Part::hole("region"),
    Part::text(" ordered "),
    Part::hole("order_id"),
];

// Equal to `HOLES`, but with its text split differently
static HOLES_SPLIT: [Part<'static>; 9] = [
    Part::text("us"),
    Part::text("er "),
    Part::hole("user_id"),
    Part::text(" "),
    Part::text("in "),
    Part::hole("region"),
    Part::text(" ord"),
    Part::text("ered "),
    Part::hole("order_id"),
];

static HOLES_DIFFERENT: [Part<'static>; 6] = [
    Part::text("user "),
    Part::hole("user_id"),
    Part::text(" in "),
    Part::hole("region"),
    Part::text(" ordered "),
    Part::hole("product_id"),
];

pub fn all(runner: &mut impl Runner) {
    let holes = Template::new(&HOLES);
    let holes_split = Template::new(&HOLES_SPLIT);
    let holes_different = Template::new(&HOLES_DIFFERENT);

    // Use an equal, but distinct string so the comparison can't be short-circuited by address
    let literal_text = String::from("an event with no properties");
    let literal = Template::literal_ref(&literal_text);

    for (name, a, b) in [
        ("literal", &LITERAL, &literal),
        ("holes", &holes, &holes),
        ("holes_split", &holes, &holes_split),
        ("holes_different", &holes, &holes_different),
        ("literal_to_holes", &LITERAL, &holes),
    ] {
        runner.bench(format!("template/eq/{name}"), || {
            black_box(a) == black_box(b)
        });
    }

    let props = emit::props! {
        user_id: 42,
        region: "some text",
        order_id: 7,
    };

    for (name, tpl) in [("literal", LITERAL), ("holes", holes)] {
        runner.bench(format!("template/by_ref/{name}"), || {
            black_box(black_box(&tpl).by_ref());
        });

        runner.bench(format!("template/hash/{name}"), || {
            let mut hasher = DefaultHasher::new();
            black_box(&tpl).hash(&mut hasher);
            hasher.finish()
        });

        bench_fmt(
            runner,
            format!("template/render/{name}"),
            tpl.render(&props),
        );
    }
}
