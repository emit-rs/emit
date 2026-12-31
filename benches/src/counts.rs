use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    env,
    hint::black_box,
};

use crate::{Runner, work::Work};

// Let any lazily initialized or amortized state settle before counting
const WARM_UP_ITERS: u64 = 64;
const ITERS: u64 = 64;

#[derive(Clone, Copy)]
struct Allocs {
    count: u64,
    bytes: u64,
}

thread_local! {
    static ALLOCS: Cell<Allocs> = const { Cell::new(Allocs { count: 0, bytes: 0 }) };
}

pub struct CountingAlloc;

impl CountingAlloc {
    fn record(size: usize) {
        let allocs = ALLOCS.get();
        ALLOCS.set(Allocs {
            count: allocs.count + 1,
            bytes: allocs.bytes + size as u64,
        });
    }
}

// SAFETY: All methods forward directly to `System`. `ALLOCS` is const-initialized and
// doesn't need to be dropped, so accessing it never allocates
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        Self::record(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        Self::record(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        Self::record(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

pub struct Counts {
    filters: Vec<String>,
}

impl Counts {
    pub fn from_args() -> Self {
        println!("case\tallocs\tbytes\tevents\tprops");

        Counts {
            // Cargo passes flags like `--bench` through to us
            filters: env::args()
                .skip(1)
                .filter(|arg| !arg.starts_with('-'))
                .collect(),
        }
    }

    fn is_match(&self, id: &str) -> bool {
        self.filters.is_empty() || self.filters.iter().any(|filter| id.contains(filter))
    }

    fn report(&self, id: &str, mut iter: impl FnMut() -> (Allocs, Work)) {
        for _ in 0..WARM_UP_ITERS {
            iter();
        }

        let mut total_allocs = Allocs { count: 0, bytes: 0 };
        let mut total_work = Work {
            events: 0,
            props: 0,
        };

        for _ in 0..ITERS {
            let (allocs, work) = iter();

            total_allocs.count += allocs.count;
            total_allocs.bytes += allocs.bytes;
            total_work.events += work.events;
            total_work.props += work.props;
        }

        // Most cases do the same work each iteration so are printed as whole numbers
        let mean = |total: u64| total as f64 / ITERS as f64;

        println!(
            "{id}\t{}\t{}\t{}\t{}",
            mean(total_allocs.count),
            mean(total_allocs.bytes),
            mean(total_work.events),
            mean(total_work.props),
        );
    }
}

fn count<O>(routine: impl FnOnce() -> O) -> (O, Allocs, Work) {
    let allocs_before = ALLOCS.get();
    let work_before = Work::current();

    let output = black_box(routine());

    let allocs = ALLOCS.get();
    let work = Work::current().since(work_before);

    (
        output,
        Allocs {
            count: allocs.count - allocs_before.count,
            bytes: allocs.bytes - allocs_before.bytes,
        },
        work,
    )
}

impl Runner for Counts {
    fn bench<O>(&mut self, id: impl AsRef<str>, mut routine: impl FnMut() -> O) {
        let id = id.as_ref();

        if self.is_match(id) {
            self.report(id, || {
                let ((), allocs, work) = count(|| drop(black_box(routine())));

                (allocs, work)
            });
        }
    }

    fn bench_with_setup<I, O>(
        &mut self,
        id: impl AsRef<str>,
        mut setup: impl FnMut() -> I,
        mut routine: impl FnMut(I) -> O,
    ) {
        let id = id.as_ref();

        if self.is_match(id) {
            self.report(id, || {
                let input = black_box(setup());
                let (_output, allocs, work) = count(|| routine(input));

                (allocs, work)
            });
        }
    }
}
