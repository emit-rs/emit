fn main() {
    let mut criterion = emit_benches::criterion();

    emit_benches::pipeline::all(&mut criterion);

    criterion.final_summary();
}
