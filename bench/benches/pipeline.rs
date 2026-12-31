fn main() {
    let mut criterion = emit_bench::criterion();

    emit_bench::pipeline::all(&mut criterion);

    criterion.final_summary();
}
