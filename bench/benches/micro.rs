fn main() {
    let mut criterion = emit_bench::criterion();

    emit_bench::micro::all(&mut criterion);

    criterion.final_summary();
}
