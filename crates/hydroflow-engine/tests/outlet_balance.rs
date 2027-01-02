//! F-2D-002. One-step mass balance on a rectangle, derived from the flux of a
//! uniform state. The reference uses physical cells counted from the southwest.
use hydroflow_engine::solver2d::{BoundaryBalance, solve_threaded, solve_with_balance};
use hydroflow_model::{
    contract::{Count, Finite, Index, Label, Positive, Timestamp, Version1},
    coordinates::{EpsgCode, PixelRegistration, ProjectedCrs, RowOrder, VerticalDatum},
    hydraulic::{Boundary, Stop},
    study::*,
};

const NX: usize = 5;
const NY: usize = 4;
const DX: f64 = 2.0;
const DY: f64 = 3.0;
const QX: f64 = 0.5;
const QY: f64 = -0.25;

fn count(n: usize) -> Count {
    Count::new(n.try_into().unwrap()).unwrap()
}

fn finite(value: f64) -> Finite {
    Finite::new(value).unwrap()
}

fn segment(edge: Edge, start: u32, end: u32, open: bool) -> BoundarySegment {
    BoundarySegment {
        edge,
        start_index: Index::new(start).unwrap(),
        end_index_exclusive: Count::new(end).unwrap(),
        condition: if open {
            BoundaryCondition::Hydraulic {
                value: Boundary::Outflow,
            }
        } else {
            BoundaryCondition::Wall {}
        },
    }
}

// Specify both index conventions directly. The west opening is at the
// southern end of the grid regardless of the storage order.
fn mixed(order: RowOrder) -> Vec<BoundarySegment> {
    use Edge::*;
    let mut segments = vec![
        segment(South, 0, 1, true),
        segment(South, 1, 5, false),
        segment(North, 0, 2, false),
        segment(North, 2, 5, true),
    ];
    segments.extend(match order {
        RowOrder::SouthToNorth => [
            segment(West, 0, 1, true),
            segment(West, 1, 4, false),
            segment(East, 0, 2, false),
            segment(East, 2, 4, true),
        ],
        RowOrder::NorthToSouth => [
            segment(West, 0, 3, false),
            segment(West, 3, 4, true),
            segment(East, 0, 2, true),
            segment(East, 2, 4, false),
        ],
    });
    segments
}

fn study(order: RowOrder, segments: Vec<BoundarySegment>, h: f64, qx: f64, qy: f64) -> Study {
    let north_first = order == RowOrder::NorthToSouth;
    Study {
        schema_version: Version1,
        name: Label::new("Uniform rectangular boundary balance").unwrap(),
        model: Model::Swe2d,
        domain: Domain {
            projected_crs: ProjectedCrs {
                epsg: EpsgCode::new(2154).unwrap(),
            },
            vertical_datum: VerticalDatum::Epsg(EpsgCode::new(5720).unwrap()),
            grid: Grid {
                columns: count(NX),
                rows: count(NY),
                origin_easting_m: finite(700000.0),
                origin_northing_m: finite(if north_first { 6600012.0 } else { 6600000.0 }),
                origin_corner: if north_first {
                    OriginCorner::NorthWest
                } else {
                    OriginCorner::SouthWest
                },
                pixel_registration: PixelRegistration::CellCorner,
                axis_order: AxisOrder::EastingNorthing,
                row_order: order,
                cell_width_m: Positive::new(DX).unwrap(),
                cell_height_m: Positive::new(DY).unwrap(),
                missing_data: MissingData::Reject,
            },
            terrain: Terrain::Grid {
                elevation_m: vec![finite(0.0); NX * NY],
            },
            terrain_metadata: None,
            exclusion_mask: None,
            probes: Vec::new(),
            sections: Vec::new(),
            structures: Vec::new(),
            refinement: None,
        },
        conditions: Conditions {
            start_time_utc: Timestamp::new("2026-01-01T00:00:00Z").unwrap(),
            duration_s: count(1),
            boundaries: segments,
            initial: Some(InitialWater {
                depth_m: vec![finite(h); NX * NY],
                qx_m2_s: vec![finite(qx); NX * NY],
                qy_m2_s: vec![finite(qy); NX * NY],
            }),
        },
        numerics: Numerics::Hydraulic {
            gravity: 4.0,
            cfl: 0.5,
            dry_depth: 1e-6,
            manning: None,
            scheme: None,
            max_runtime_ms: None,
            threads: count(1),
        },
        outputs: Outputs {
            hazard: None,
            every_steps: count(1),
            fields: [
                FieldName::Depth,
                FieldName::VelocityEast,
                FieldName::VelocityNorth,
            ]
            .map(|name| OutputField {
                name,
                unit: name.unit(),
                dimensions: FieldDimensions::HorizontalGrid {
                    vertical: VerticalSampling::DepthAverage {},
                },
            })
            .into(),
        },
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Update {
    time: f64,
    h: Vec<f64>,
    qx: Vec<f64>,
    qy: Vec<f64>,
}

fn one_step(input: &Study, threads: usize) -> (Update, BoundaryBalance) {
    input.validate().unwrap();
    let mut hydraulic = input.hydraulic_study().unwrap();
    hydraulic.stop = Stop::Steps(1);
    let mut update = None;
    let mut observe = |step, time, h: &[f64], qx: &[f64], qy: &[f64]| {
        if step == 1 {
            update = Some(Update {
                time,
                h: h.into(),
                qx: qx.into(),
                qy: qy.into(),
            });
        }
        Ok(())
    };
    let balance = if threads == 1 {
        solve_with_balance(&hydraulic, &mut observe).unwrap()
    } else {
        let (balance, workers) = solve_threaded(&hydraulic, threads, &mut observe).unwrap();
        assert_eq!(workers, threads);
        balance
    };
    (update.unwrap(), balance)
}

fn close(actual: f64, expected: f64) {
    let allowance = 64.0 * f64::EPSILON * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= allowance,
        "actual {actual}, expected {expected}"
    );
}

#[test]
fn signed_volume_and_each_cell_obey_the_open_lengths() {
    // At h=1 the velocities equal the specific discharges. Wave celerity is 2.
    // The slower speed crosses half of the shorter side of a cell.
    let dt = 0.5 / (2.0 * (QY.abs() + 2.0) / DX);
    let inflow = dt * (QX * DY - QY * 3.0 * DX);
    let outflow = dt * (QX * 2.0 * DY - QY * DX);
    let mut baseline = None;
    let order = RowOrder::NorthToSouth;
    for reverse in [false, true] {
        let mut segments = mixed(order);
        if reverse {
            segments.reverse();
        }
        let input = study(order, segments, 1.0, QX, QY);
        for threads in [1, 3] {
            let (update, balance) = one_step(&input, threads);
            close(update.time, dt);
            close(balance.inflow_m3, inflow);
            close(balance.outflow_m3, outflow);
            close(balance.backflow_m3, inflow);
            assert_eq!(balance.first_backflow_s, Some(0.0));
            assert_eq!(balance.first_approximate_outflow_s, Some(0.0));
            assert_eq!(update.h.len(), NX * NY);
            // All four uniform fluxes cancel. Each mirror wall removes
            // the outward flux of the corresponding uniform face.
            for (i, &depth) in update.h.iter().enumerate() {
                let (x, y) = (i % NX, i / NX);
                let mut rate = 0.0;
                if x == 0 && y != 0 {
                    rate -= QX / DX;
                }
                if x == NX - 1 && y < 2 {
                    rate += QX / DX;
                }
                if y == 0 && x != 0 {
                    rate -= QY / DY;
                }
                if y == NY - 1 && x < 2 {
                    rate += QY / DY;
                }
                close(depth, 1.0 + dt * rate);
            }
            let volume_change = update.h.iter().map(|h| (h - 1.0) * DX * DY).sum();
            close(volume_change, inflow - outflow);
            let result = (update, balance);
            assert_eq!(baseline.get_or_insert_with(|| result.clone()), &result);
        }
    }
}

#[test]
fn mixed_faces_preserve_quiescent_water_and_dry_bed() {
    for h in [1.0, 0.0] {
        let order = RowOrder::NorthToSouth;
        let input = study(order, mixed(order), h, 0.0, 0.0);
        let (update, balance) = one_step(&input, 3);
        assert_eq!(update.h, vec![h; NX * NY]);
        assert_eq!(update.qx, vec![0.0; NX * NY]);
        assert_eq!(update.qy, vec![0.0; NX * NY]);
        assert_eq!(
            (balance.inflow_m3, balance.outflow_m3, balance.backflow_m3),
            (0.0, 0.0, 0.0)
        );
        assert_eq!(balance.first_backflow_s, None);
    }
}

#[test]
fn homogeneous_subsegments_match_whole_edges() {
    let order = RowOrder::NorthToSouth;
    for open in [true, false] {
        let mut whole = Vec::new();
        let mut split = Vec::new();
        for (edge, end) in [
            (Edge::West, 4),
            (Edge::East, 4),
            (Edge::South, 5),
            (Edge::North, 5),
        ] {
            whole.push(segment(edge, 0, end, open));
            split.push(segment(edge, 1, end, open));
            split.push(segment(edge, 0, 1, open));
        }
        let a = one_step(&study(order, whole, 1.0, QX, QY), 1);
        let b = one_step(&study(order, split, 1.0, QX, QY), 3);
        assert_eq!(a, b);
    }
}

#[test]
fn malformed_partitions_and_periodic_mixes_are_rejected() {
    let order = RowOrder::NorthToSouth;
    study(order, mixed(order), 1.0, QX, QY)
        .hydraulic_study()
        .unwrap();
    for (name, start, end) in [
        ("gap", 2, 5),
        ("overlap", 0, 5),
        ("empty", 1, 1),
        ("overshoot", 1, 6),
    ] {
        let mut segments = mixed(order);
        segments[1] = segment(Edge::South, start, end, false);
        assert!(
            study(order, segments, 1.0, QX, QY)
                .hydraulic_study()
                .is_err(),
            "{name}"
        );
    }
    let mut segments = mixed(order);
    segments[1].condition = BoundaryCondition::Hydraulic {
        value: Boundary::Periodic { bed_offset_m: 0.0 },
    };
    assert!(
        study(order, segments, 1.0, QX, QY)
            .hydraulic_study()
            .is_err()
    );
}

#[test]
fn south_to_north_study_rows_remain_unsupported() {
    // The v1 Study raster starts in the northwest; HydraulicStudy arrays
    // produced by conversion instead start in the southwest.
    let order = RowOrder::SouthToNorth;
    let input = study(order, mixed(order), 1.0, QX, QY);
    let error = input.validate().unwrap_err().to_string();
    assert!(error.contains("row_order"), "{error}");
    assert!(input.hydraulic_study().is_err());
}
