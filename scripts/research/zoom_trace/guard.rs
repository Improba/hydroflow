
/// Sample the remaining depth allowed by the actual accepted D1 outflow test.
pub(super) fn zoom_headroom(grid: &Grid, state: &State, x: &Sweep, y: &Sweep, dt: Real) -> (Real, usize) {
    let cx = dt / grid.dx;
    let cy = dt / grid.dy;
    grid.representative_blocks()
        .flatten()
        .map(|i| {
            let a = x.balance(grid.faces(i, Axis::X));
            let b = y.balance(grid.faces(i, Axis::Y));
            let out = cx * a.outflow() + cy * b.outflow();
            (state.h[i] - out, i)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .expect("validated nonempty grid")
}
