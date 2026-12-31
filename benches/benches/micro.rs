fn main() {
    let mut criterion = emit_benches::criterion();

    emit_benches::micro::all(&mut criterion);

    criterion.final_summary();
}
