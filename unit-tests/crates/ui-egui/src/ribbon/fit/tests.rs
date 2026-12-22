#[test]
fn hostile_widths_do_not_panic() {
    let groups = [w(f32::NAN, f32::INFINITY, -1.0), w(f32::MAX, f32::MAX, f32::MAX)];
    let _ = plan(&groups, f32::NAN);
    let _ = plan(&[], 10.0);
}
