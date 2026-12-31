/*!
Count the work done by each benchmark case instead of timing it.
*/

use emit_benches::counts::{CountingAlloc, Counts};

// Only this target counts allocations, so the timed ones aren't affected by it
#[global_allocator]
static ALLOC: CountingAlloc = CountingAlloc;

fn main() {
    let mut counts = Counts::from_args();

    emit_benches::micro::all(&mut counts);
    emit_benches::pipeline::all(&mut counts);
}
