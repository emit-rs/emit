use std::sync::LazyLock;

use emit::{
    Filter, Level,
    level::MinLevelFilter,
    platform::{rand_rng::RandRng, system_clock::SystemClock, thread_local_ctxt::ThreadLocalCtxt},
    runtime::{AmbientRuntime, AmbientSlot, Runtime},
};
use emit_traceparent::{TraceparentCtxt, TraceparentFilter};

use crate::work::CountingEmitter;

pub static STATIC: Runtime<CountingEmitter, MinLevelFilter, ThreadLocalCtxt, SystemClock, RandRng> =
    Runtime::build(
        CountingEmitter,
        MinLevelFilter::new(Level::Info),
        ThreadLocalCtxt::shared(),
        SystemClock::new(),
        RandRng::new(),
    );

pub fn ambient() -> &'static AmbientRuntime<'static> {
    static SLOT: AmbientSlot = AmbientSlot::new();
    static INIT: LazyLock<&'static AmbientRuntime<'static>> = LazyLock::new(|| {
        emit::setup()
            .emit_to(CountingEmitter)
            .emit_when(emit::level::min_filter(Level::Info))
            .init_slot(&SLOT)
            .get()
    });

    *INIT
}

pub fn traceparent() -> &'static AmbientRuntime<'static> {
    static SLOT: AmbientSlot = AmbientSlot::new();
    static INIT: LazyLock<&'static AmbientRuntime<'static>> = LazyLock::new(|| {
        emit::setup()
            .emit_to(CountingEmitter)
            .emit_when(TraceparentFilter::new().and_when(emit::level::min_filter(Level::Info)))
            .map_ctxt(TraceparentCtxt::new)
            .init_slot(&SLOT)
            .get()
    });

    *INIT
}
