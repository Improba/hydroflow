//! D9: a sloping rough channel of 1 km, one row of 10 m cells, finds its
//! normal depth and a steady discharge in two hours.

use crate::case::{Case, Edge, start};

const SLOPE: f64 = 0.001;
const MANNING: f64 = 0.03;
const Q: f64 = 1.0;
const DX: f64 = 10.0;
const CELLS: usize = 100;
const TIME: f64 = 2.0 * 3600.0;
/// D9: depth at mid-channel against the normal depth, and every face discharge
/// against the inflow.
const DEPTH_LIMIT: f64 = 0.01;
const DISCHARGE_LIMIT: f64 = 1e-6;

#[test]
fn d9_channel() {
    // Manning's law of a wide channel: q = h^(5/3) sqrt(slope) / n, 0.969 m.
    let normal = (Q * MANNING / SLOPE.sqrt()).powf(0.6);
    let bed: Vec<f64> = (0..CELLS)
        .map(|i| SLOPE * DX * (CELLS as f64 - i as f64 - 0.5))
        .collect();
    let last = bed[CELLS - 1];
    let mut case = Case::new(CELLS, 1, DX, bed, vec![normal / 2.0; CELLS]);
    case.manning.fill(MANNING);
    case.sides[0] = Edge::Discharge { q: Q, speed: None };
    case.sides[1] = Edge::Level {
        eta: last + normal,
        speed: 0.0,
    };
    let mut watch = start("D9", &case);
    watch.run("D9", TIME);
    let h = &watch.state.h;
    let depth = (h[CELLS / 2 - 1] + h[CELLS / 2]) / 2.0;
    let unsteady = watch
        .fx
        .iter()
        .fold(0.0_f64, |m, f| m.max((f / Q - 1.0).abs()));
    println!(
        "D9: depth {depth:.5} m, normal {normal:.5} m ({:+.3} %), discharge off by {unsteady:e}",
        100.0 * (depth / normal - 1.0)
    );
    assert!(
        (depth / normal - 1.0).abs() <= DEPTH_LIMIT,
        "D9: depth {depth} against {normal}"
    );
    assert!(
        unsteady <= DISCHARGE_LIMIT,
        "D9: discharge off by {unsteady:e}"
    );
}
