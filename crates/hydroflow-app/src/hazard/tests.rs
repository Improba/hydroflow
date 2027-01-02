use super::*;
use hydroflow_engine::solver2d::BoundaryBalance;
use serde_json::{Value, json};

type State = [Vec<f64>; 3];

fn study(columns: usize, rows: usize, dry: f64, thresholds: &[f64]) -> Study {
    let mut value: Value = serde_json::from_slice(include_bytes!(
        "../../../hydroflow-model/examples/hydraulic.json"
    ))
    .unwrap();
    let zeros = vec![0.0; columns * rows];
    value["domain"]["grid"]["columns"] = json!(columns);
    value["domain"]["grid"]["rows"] = json!(rows);
    value["domain"]["terrain"]["elevation_m"] = json!(zeros);
    value["conditions"]["initial"] = json!({"depth_m": zeros, "qx_m2_s": zeros, "qy_m2_s": zeros});
    for segment in value["conditions"]["boundaries"].as_array_mut().unwrap() {
        let along_rows = segment["edge"] == "east" || segment["edge"] == "west";
        segment["end_index_exclusive"] = json!(if along_rows { rows } else { columns });
    }
    value["numerics"]["dry_depth"] = json!(dry);
    value["numerics"].as_object_mut().unwrap().remove("manning");
    value["outputs"]["hazard"] = json!({ "depth_thresholds_m": thresholds });
    let study: Study = serde_json::from_value(value).unwrap();
    study.validate().unwrap();
    study
}

fn record(study: &Study, workers: usize, states: &[(f64, State)]) -> HazardMaps {
    let mut maps = HazardMaps::new(study, &study.hydraulic_study().unwrap()).unwrap();
    Workers::with(workers, |workers| {
        for (step, (time, [h, qx, qy])) in states.iter().enumerate() {
            maps.observe(step as u64, *time, [h, qx, qy], workers);
        }
        Ok(())
    })
    .unwrap();
    maps
}

fn bytes(maps: &HazardMaps) -> Vec<u8> {
    let mut bytes = Vec::new();
    maps.write(&mut bytes).unwrap();
    bytes
}

fn restart(step: u64, time: f64, [h, qx, qy]: State) -> Restart {
    Restart {
        step,
        time,
        h,
        qx,
        qy,
        balance: BoundaryBalance::default(),
        enriched: None,
        faces: None,
        openings: None,
        fine: None,
    }
}

#[test]
fn values_follow_a_flood_worked_out_by_hand() {
    // One row of three cells. The first floods twice, the second holds only
    // thin water, the third is wet from the start and never dries.
    let study = study(3, 1, 0.125, &[0.125, 1.0]);
    let state = |h: [f64; 3], qx: [f64; 3], qy: [f64; 3]| [h.to_vec(), qx.to_vec(), qy.to_vec()];
    let none = [0.0; 3];
    let states = [
        (0.0, state([0.0, 0.0, 0.5], none, none)),
        (
            1.0,
            state([2.0, 0.125, 0.5], [6.0, 9.0, 0.0], [8.0, 9.0, 0.0]),
        ),
        (
            2.5,
            state([0.5, 0.0, 0.5], [0.0, 0.0, 0.5], [3.0, 0.0, 0.0]),
        ),
        (3.0, state([0.125, 0.0, 0.5], none, none)),
        (5.0, state([2.0, 0.0, 0.25], none, none)),
        (9.0, state([1.5, 0.0, 0.25], none, none)),
    ];
    let maps = record(&study, 1, &states);
    let row = |quantity| maps.rows(quantity).collect::<Vec<_>>();
    assert_eq!(row(Quantity::MaxDepth), [Some(2.0), None, Some(0.5)]);
    // The first of two equal peaks counts.
    assert_eq!(row(Quantity::MaxDepthTime), [Some(1.0), None, Some(0.0)]);
    // The fastest moment is not the one with the greatest depth times speed.
    assert_eq!(row(Quantity::MaxSpeed), [Some(6.0), None, Some(1.0)]);
    assert_eq!(row(Quantity::MaxDepthSpeed), [Some(10.0), None, Some(0.5)]);
    assert_eq!(row(Quantity::Arrival(0)), [Some(1.0), None, Some(0.0)]);
    assert_eq!(row(Quantity::Duration(0)), [Some(6.0), None, Some(9.0)]);
    assert_eq!(row(Quantity::Arrival(1)), [Some(1.0), None, None]);
    assert_eq!(row(Quantity::Duration(1)), [Some(5.5), None, Some(0.0)]);
}

/// A deterministic sequence of rough states, with dry spells of whole blocks.
fn rough_states(cells: usize, count: usize) -> Vec<(f64, State)> {
    let mut seed = 7_u64;
    let mut next = move || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 40) as f64 / f64::from(1 << 24)
    };
    (0..count)
        .map(|step| {
            let state = [0.3, 0.5, 0.5].map(|shift| {
                (0..cells)
                    .map(|cell| match (cell / 100 + step) % 3 {
                        0 => next() - shift,
                        _ => 0.0,
                    })
                    .collect::<Vec<f64>>()
            });
            let [h, qx, qy] = state;
            let h = h.into_iter().map(|h| h.max(0.0)).collect();
            (step as f64 * 0.1, [h, qx, qy])
        })
        .collect()
}

#[test]
fn shortcuts_and_workers_do_not_change_a_bit() {
    let (columns, rows) = (150, 11);
    let cells = columns * rows;
    let dry = 0.01;
    let study = study(columns, rows, dry, &[0.01, 0.3]);
    let states = rough_states(cells, 40);
    let maps = record(&study, 1, &states);
    assert_eq!(bytes(&maps), bytes(&record(&study, 4, &states)));

    let flipped = |cell: usize| (rows - 1 - cell / columns) * columns + cell % columns;
    let speed: Vec<_> = maps.rows(Quantity::MaxSpeed).collect();
    let product: Vec<_> = maps.rows(Quantity::MaxDepthSpeed).collect();
    for cell in 0..cells {
        let mut expected = None;
        for (_, [h, qx, qy]) in &states {
            if h[cell] > dry {
                let v = libm::hypot(qx[cell] / h[cell], qy[cell] / h[cell]);
                let (a, b) = expected.unwrap_or((0.0_f64, 0.0_f64));
                expected = Some((a.max(v), b.max(h[cell] * v)));
            }
        }
        assert_eq!(speed[flipped(cell)].zip(product[flipped(cell)]), expected);
    }
}

#[test]
fn a_stored_history_continues_and_rejects_other_states() {
    let study = study(150, 3, 0.01, &[0.01, 0.3]);
    let hydraulic = study.hydraulic_study().unwrap();
    let states = rough_states(450, 30);
    let whole = bytes(&record(&study, 1, &states));
    for cut in [1, 12, 29] {
        let stored = bytes(&record(&study, 1, &states[..=cut]));
        let mut maps = HazardMaps::read(&stored, &study, &hydraulic).unwrap();
        assert_eq!(bytes(&maps), stored);
        let (time, state) = states[cut].clone();
        maps.validate_restore(&restart(cut as u64, time, state.clone()))
            .unwrap();
        for wrong in [
            restart(cut as u64 + 1, time, state.clone()),
            restart(cut as u64, time + 1.0, state),
            restart(cut as u64, time, states[cut - 1].1.clone()),
        ] {
            assert!(maps.validate_restore(&wrong).is_err());
        }
        Workers::with(2, |workers| {
            for (step, (time, [h, qx, qy])) in states.iter().enumerate().skip(cut + 1) {
                maps.observe(step as u64, *time, [h, qx, qy], workers);
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(bytes(&maps), whole);
    }
    for damaged in [&whole[..whole.len() - 1], &whole[1..], b"", b"{}\n"] {
        assert!(HazardMaps::read(damaged, &study, &hydraulic).is_err());
    }
    let mut other = study.clone();
    other.outputs.hazard.as_mut().unwrap().depth_thresholds_m[1] = Positive::new(0.4).unwrap();
    assert!(HazardMaps::read(&whole, &other, &hydraulic).is_err());
}

#[test]
fn dry_land_costs_no_storage() {
    let study = study(1000, 200, 0.01, &[0.1]);
    let mut state = [(); 3].map(|()| vec![0.0; 200_000]);
    let empty = bytes(&record(&study, 1, &[(0.0, state.clone())]));
    assert!(empty.len() < 512);
    state[0][150_000] = 1.0;
    let one = bytes(&record(&study, 1, &[(0.0, state)]));
    assert_eq!(one.len(), empty.len() + 8 + 64 * 7 * 8);
}
