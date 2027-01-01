//! Levels of structures on lines that meet the grid within rounding.

use super::structures::{square, tall, with};
use super::*;

/// The ground follows the ceiling of a gate and touches it in the middle of each cell side.
#[test]
fn a_sloping_ceiling_on_the_ground_is_closed() {
    let gate = |points: &[f64], turn: bool, lift: f64| {
        let mut points = points.to_vec();
        if turn {
            points.reverse();
        }
        let line: Vec<_> = points.iter().map(|y| [2.0, *y]).collect();
        let top: Vec<_> = points.iter().map(|y| 0.125 + 0.125 * y + lift).collect();
        let mut study = tall(
            0.0,
            json!([{"id": "gate", "line": line, "source": "Test", "openings": [
            {"bottom_m": 0.0, "top_m": top, "contraction": 1.0, "coefficient": 1.0}]}]),
        );
        study.bed = (0..24).map(|c| (f64::from(c / 4) + 1.5) / 8.0).collect();
        study
    };
    let middles = [
        0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0,
    ];
    let thirds = [0.0, 1.1, 2.3, 2.9, 4.7, 6.0];
    // A point beside a row of centres, nearer than the rounding of the coordinates.
    let beside = [0.0, 1.500_000_4, 6.0];
    for points in [
        &[0.0, 6.0][..],
        &[0.0, 3.0, 6.0],
        &middles,
        &thirds,
        &beside,
    ] {
        for turn in [false, true] {
            reject(&gate(points, turn, 0.0), "below the ground");
            reject(&gate(points, turn, 9e-5), "below the ground");
            let open = gate(points, turn, 2e-4).face_openings().unwrap();
            assert!(open.iter().all(|face| face.top > face.bottom));
        }
    }
    // The same beside a centre on a grid whose size is not a round number.
    let size = 0.666_666_6;
    let mut study = tall(
        0.0,
        json!([{"id": "gate", "line": [[1.25, 0.0], [1.25, 1.0], [1.25, 4.0 - 4e-7]],
            "source": "Test", "openings": [{"bottom_m": 0.0,
            "top_m": [0.125, 0.25, (5.0 - 4e-7) / 8.0], "contraction": 1.0, "coefficient": 1.0}]}]),
    );
    (study.dx, study.dy) = (size, size);
    study.bed = (0..24)
        .map(|c| (1.0 + (f64::from(c / 4) + 0.5) * size) / 8.0)
        .collect();
    reject(&study, "below the ground");
}

/// The line meets a row of centres at a very small angle. Its level is that of its point nearest
/// to the centre of the face, wherever it crosses the row.
#[test]
fn a_line_that_grazes_a_row_of_centres_keeps_its_levels() {
    let gate = json!({"id": "gate", "line": [[0.0, 14.999983], [20.0, 15.000003], [40.0, 15.000023]],
        "direction": [1.0, 1.0], "source": "Test", "openings": [
            {"bottom_m": 0.0, "top_m": [0.1, 0.6, 1.1], "contraction": 1.0, "coefficient": 1.0}]});
    let mut study = square(0.55, gate);
    (study.dx, study.dy) = (10.0, 10.0);
    let faces = study.face_openings().unwrap();
    let crossing = faces.iter().find(|face| face.axis == 0).unwrap();
    assert!((crossing.top - 0.6).abs() < 1e-6 && crossing.cell == [2, 1]);
    study.bed[..8].fill(0.6);
    study.bed[8..].fill(1.1);
    reject(&study, "below the ground");
    // Along the row within rounding: the true crossing is beside another link.
    let gate = json!({"id": "gate", "line": [[10.0, 14.999_999_999_996_362], [40.0, 15.000_000_000_007_276]],
        "direction": [1.0, 1.0], "source": "Test", "openings": [
            {"bottom_m": 0.0, "top_m": [0.1, 1.6], "contraction": 1.0, "coefficient": 1.0}]});
    let mut study = square(2.0, gate);
    (study.dx, study.dy) = (10.0, 10.0);
    study.bed[4..6].fill(0.45);
    reject(&study, "below the ground");
}

/// On a long grid the coordinates round by more than their exact unit.
#[test]
fn a_line_along_a_column_of_a_long_grid_keeps_its_levels() {
    let (west, east) = (7.350_000_000_000_773, 7.350_000_000_000_728);
    let gate = json!({"id": "gate", "line": [[west, 7.0], [east, 14.0]], "source": "Test", "openings": [
        {"bottom_m": 0.0, "top_m": [0.1, 1.1], "contraction": 1.0, "coefficient": 1.0}]});
    let cells = 12_000 * 40;
    let mut study = HydraulicStudy {
        nx: 12_000,
        ny: 40,
        dx: 0.7,
        dy: 0.7,
        bed: vec![2.0; cells],
        h: vec![1.0; cells],
        qx: vec![0.0; cells],
        qy: vec![0.0; cells],
        ..with(json!([gate]))
    };
    study.bed[120_009..120_011].fill(0.45);
    reject(&study, "below the ground");
    // A wall within 1 mm of the tip, near its first end.
    let corner = json!({"id": "corner", "openings": [], "source": "Test",
        "line": [[west, 6.0], [east, 7.350_004], [6.7, 7.349_998], [5.0, 7.349_998]]});
    let wall = json!({"id": "wall", "openings": [], "source": "Test",
        "line": [[east, 7.349_002], [9.0, 7.349_002]]});
    study.structures = serde_json::from_value(json!([corner, wall])).unwrap();
    reject(&study, "within 1 mm");
}

/// A point beside a side moves to it for its levels as for its faces.
#[test]
fn a_point_beside_a_side_moves_to_it_for_good() {
    let gate = json!({"id": "gate", "line": [[0.000_000_9, 0.0], [0.03, 20.01]], "source": "Test",
        "openings": [{"bottom_m": 0.0, "top_m": [20.1, 0.1], "contraction": 1.0, "coefficient": 1.0}]});
    let (nx, ny, size) = (100, 2_001, 0.01);
    let bed = |cell: usize| 20.1 - 20.0 * ((cell / nx) as f64 + 0.5) * size / 20.01;
    let study = HydraulicStudy {
        nx,
        ny,
        dx: size,
        dy: size,
        bed: (0..nx * ny).map(bed).collect(),
        h: vec![1.0; nx * ny],
        qx: vec![0.0; nx * ny],
        qy: vec![0.0; nx * ny],
        ..with(json!([gate]))
    };
    reject(&study, "below the ground");
}
