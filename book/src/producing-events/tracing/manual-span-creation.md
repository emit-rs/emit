# Manual span creation

## Creating `SpanGuard`s

The `#[span]` attribute [includes a `guard` control parameter](./manual-span-completion.md) that gives you access to a [`SpanGuard`](https://docs.rs/emit/2.23.0/emit/span/struct.SpanGuard.html) to manually complete it. The `#[span]` attribute takes care of constructing the `SpanGuard` for you and ensuring any ambient span properties are active in the body of your annotated function. See [Manual span completion](./manual-span-completion.md) for more details.

You can also create `SpanGuard`s manually with the [`span_guard!`](https://docs.rs/emit/2.23.0/emit/macro.span_guard.html) macro if you can't or don't want to use the `#[span]` attribute:

```rust
# extern crate emit;
let (mut span, frame) = emit::span_guard!("manual span");

frame.call(move || {
    span.start();

    // Your code goes here
})
```

The `span_guard!` macro returns a tuple of [`SpanGuard`](https://docs.rs/emit/2.23.0/emit/span/struct.SpanGuard.html) for completing the span, and [`Frame`](https://docs.rs/emit/2.23.0/emit/frame/struct.Frame.html) for activating the span's ambient trace and span ids for correlation.

The syntax accepted by the `span_guard!` macro is the same as the [`#[span]`](https://docs.rs/emit/2.23.0/emit/attr.span.html) attribute.

**Make sure you call [`SpanGuard::start`](https://docs.rs/emit/2.23.0/emit/span/struct.SpanGuard.html#method.start) in the closure in [`Frame::call`](https://docs.rs/emit/2.23.0/emit/frame/struct.Frame.html#method.call) or async block in [`Frame::in_future`](https://docs.rs/emit/2.23.0/emit/frame/struct.Frame.html#method.in_future)**. If you don't call `SpanGuard::start`, the span won't be emitted. If you don't call it within the frame, the span may be emitted early and without its ambient context.

Using `SpanGuard`s is the recommended way to trace code with `emit`. It applies filtering for you, so the span is only created if it matches the configured filter. It also ensures a span is emitted even if the traced code panics or otherwise returns without explicitly completing.

## Creating spans without a `SpanGuard`

In cases where sampling or filtering aren't used, or when execution of a single span is split across multiple functions, you can create spans without using a `SpanGuard`:

```rust
# extern crate emit;
// Create a new span context that is a child of the current one
// This context can be freely copied or stored elsewhere
let ctxt = emit::SpanCtxt::current(emit::ctxt())
    .new_child(emit::rng());

// Push the span onto the current context when you're about to execute
// some code within it
ctxt.push(emit::ctxt())
    .call(move || {
        let timer = emit::Timer::start(emit::clock());

        // Your code goes here
        let sleep_ms = 1200;
        std::thread::sleep(std::time::Duration::from_millis(sleep_ms));

        // Make sure you complete the span in the frame.
        // This is especially important for futures, otherwise the span may
        // complete before the future does
        emit::emit!(
            extent: timer,
            "wait a bit",
            evt_kind: "span",
            sleep_ms,
        );
    });
```

This approach can be used, for example, in web frameworks that split request handling across multiple independent function calls.

You can pass additional details about your span to the context in the form of an event:

```rust
# extern crate emit;
let ctxt = emit::SpanCtxt::current(emit::ctxt())
    .new_child(emit::rng());

// The `emit::evt!` includes extra context for our span that isn't intended to become ambient, in this case:
// - `span_name`: `wait a bit`
// - `span_kind`: `consumer`
ctxt.push_for(
    emit::ctxt(),
    emit::evt!("wait a bit", evt_kind: "span", span_kind: "consumer")
).call(move || {
    let timer = emit::Timer::start(emit::clock());

    // Your code goes here

    emit::emit!(
        extent: timer,
        "wait a bit",
        evt_kind: "span",
        sleep_ms,
    );
});
```

## Creating spans without ambient context

Trace and span ids don't need to be managed by `emit` if you have another scheme in mind. In these cases, they can be attached as regular properties to the span event:

```rust
# extern crate emit;
let timer = emit::Timer::start(emit::clock());

// Your code goes here
let sleep_ms = 1200;
std::thread::sleep(std::time::Duration::from_millis(sleep_ms));

emit::emit! {
    extent: timer,
    "wait a bit",
    evt_kind: "span",
    trace_id: "4bf92f3577b34da6a3ce929d0e0e4736",
    span_id: "00f067aa0ba902b7",
    sleep_ms,
}
```

The call above shows the minimum set of [well-known span properties](./data-model.md) that are needed to treat an event as a span:

- `extent` given explicitly as a [a time range](../../reference/events.md#time-range-extents), such as a [`Timer`](https://docs.rs/emit/2.23.0/emit/timer/struct.Timer.html), or `Range<Timestamp>`.
- `evt_kind` with the value `"span"`.
- `trace_id` and `span_id` with a formatted or structured [`TraceId`](https://docs.rs/emit/2.23.0/emit/span/struct.TraceId.html) and [`SpanId`](https://docs.rs/emit/2.23.0/emit/span/struct.SpanId.html).

`emit` also defines a [`Span`](https://docs.rs/emit/2.23.0/emit/span/struct.Span.html) type, which are a kind of [`Event`](https://docs.rs/emit/2.23.0/emit/struct.Event.html) specialized for spans in a distributed trace. You can construct a `Span` event manually:

```rust
# extern crate emit;
let timer = emit::Timer::start(emit::clock());

// Your code goes here
let sleep_ms = 1200;
std::thread::sleep(std::time::Duration::from_millis(sleep_ms));

// Construct a `Span` manually
let span = emit::Span::new(
    // The module that created the span
    emit::mdl!(),
    // The extent of the span
    timer,
    // Additional properties for the span
    emit::props! {
        // The name of the span
        span_name: "wait a bit",
        // The trace id the span belongs to
        trace_id: 0x4bf92f3577b34da6a3ce929d0e0e4736,
        // The id of the span itself
        span_id: 0x00f067aa0ba902b7,
    },
);

emit::emit! { evt: span };
```

Note that when emitting spans as regular events that you still thread the trace context around somehow, otherwise other events emitted within its execution won't be correlated with it.
