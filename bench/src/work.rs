use std::{cell::Cell, hint::black_box, ops::ControlFlow, time::Duration};

use emit::{Emitter, Props, event::ToEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Work {
    pub events: u64,
    pub props: u64,
}

thread_local! {
    static WORK: Cell<Work> = const { Cell::new(Work { events: 0, props: 0 }) };
}

impl Work {
    pub fn current() -> Self {
        WORK.get()
    }

    pub fn since(self, earlier: Self) -> Self {
        Work {
            events: self.events - earlier.events,
            props: self.props - earlier.props,
        }
    }
}

pub struct CountingEmitter;

impl Emitter for CountingEmitter {
    fn emit<E: ToEvent>(&self, evt: E) {
        let evt = evt.to_event();

        let mut props = 0;
        let _ = evt.props().for_each(|k, v| {
            black_box((&k, &v));
            props += 1;

            ControlFlow::Continue(())
        });

        black_box((evt.mdl(), evt.tpl(), evt.extent()));

        let work = WORK.get();
        WORK.set(Work {
            events: work.events + 1,
            props: work.props + props,
        });
    }

    fn blocking_flush(&self, _: Duration) -> bool {
        true
    }
}

#[track_caller]
pub fn expect_events<O>(id: &str, expected: u64, routine: impl FnOnce() -> O) {
    let before = Work::current();
    black_box(routine());
    let actual = Work::current().since(before).events;

    assert_eq!(expected, actual, "unexpected number of events from `{id}`");
}
