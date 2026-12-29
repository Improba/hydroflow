use super::*;
use crate::execution::{Outcome, wet::attach_measurements};
use crate::model::parse_case;

const ISLAND_CASE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../validation/cases/a02-lac-au-repos-ile/case.toml"
));
const BUILDING_CASE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../validation/cases/l09-batiment-isole/case.toml"
));
const RITTER_CASE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../validation/cases/a06-rupture-fond-sec/case.toml"
));

fn initial(study: &HydraulicStudy) -> Frame {
    Frame {
        h: study.h.clone(),
        qx: study.qx.clone(),
        qy: study.qy.clone(),
    }
}

fn failures(case: &Case, reducer: AllSteps) -> Vec<String> {
    let mut outcome = Outcome::default();
    attach_measurements(
        case,
        &mut outcome,
        [(reducer.metrics(), "all-accepted-states")],
    )
    .unwrap();
    outcome
        .metrics
        .into_iter()
        .filter(|metric| {
            metric
                .comparisons
                .iter()
                .any(|comparison| !comparison.passed)
        })
        .map(|metric| metric.name)
        .collect()
}

#[test]
fn island_fixture_has_the_emergent_cone_and_block_and_an_exact_rest_state() {
    let case = parse_case(ISLAND_CASE).unwrap();
    let study = &cases::studies(&case).unwrap().unwrap()[0].study;
    let at = |i: usize, j: usize| j * 64 + i;
    assert_eq!((study.nx, study.ny), (64, 64));
    assert_eq!(study.bed[at(44, 10)], 2.5);
    assert_eq!(study.h[at(49, 15)], 0.0);
    assert!(study.h[at(50, 15)] > 0.0);
    assert!(study.bed[at(19, 39)] > 2.0);
    assert_eq!(study.h[at(19, 39)], 0.0);
    assert!(study.h[at(7, 7)] > 0.0);
    let mut reducer = AllSteps::new(&case).unwrap();
    reducer.observe(study, 0, &initial(study));
    assert!(failures(&case, reducer).is_empty());
}

#[test]
fn island_keeps_initial_masks_and_catches_subcutoff_leak_and_dry_momentum() {
    let case = parse_case(ISLAND_CASE).unwrap();
    let study = &cases::studies(&case).unwrap().unwrap()[0].study;
    let dry = 10 * 64 + 44;
    let wet = 7 * 64 + 7;
    let mut reducer = AllSteps::new(&case).unwrap();
    reducer.observe(study, 0, &initial(study));
    let mut faulty = initial(study);
    faulty.h[dry] = study.dry_depth / 2.0;
    faulty.qy[dry] = 1e-8;
    faulty.h[wet] = -1e-8;
    reducer.observe(study, 1, &faulty);
    reducer.observe(study, 2, &initial(study));
    assert_eq!(
        failures(&case, reducer),
        [
            "max-surface-deviation",
            "max-discharge",
            "min-depth",
            "max-depth-initially-dry"
        ]
    );
}

#[test]
fn a06_samples_the_first_strict_crossing_and_intermediate_peak_in_each_orientation() {
    let case = parse_case(RITTER_CASE).unwrap();
    let runs = cases::studies(&case).unwrap().unwrap();
    for (run, (dry, arriving)) in runs.iter().zip([(300, 240), (1200, 960)]) {
        let study = &run.study;
        let mut probes = WettingProbe::for_case(&case.id, study).unwrap().into_iter();
        let mut dry_probe = probes.next().unwrap();
        let mut probe = probes.next().unwrap();
        let mut frame = initial(study);
        assert_eq!(dry_probe.cell, dry);
        assert_eq!(probe.cell, arriving);
        assert_eq!(frame.h[dry], 0.0);
        assert_eq!(frame.h[arriving], 0.0);
        for (step, depth) in [
            0.0,
            study.dry_depth,
            study.dry_depth.next_up(),
            0.003,
            0.002,
        ]
        .into_iter()
        .enumerate()
        {
            frame.h[arriving] = depth;
            probe.observe(step as u64, step as f64 * 0.5, &frame);
            dry_probe.observe(step as u64, step as f64 * 0.5, &frame);
        }
        let first = probe.first_wetting.unwrap();
        assert_eq!((first.step, first.elapsed_s), (2, 1.0));
        assert_eq!((probe.peak.step, probe.peak.elapsed_s), (3, 1.5));
        assert_eq!(probe.peak_depth_m, 0.003);
        assert!(dry_probe.first_wetting.is_none());
        assert_eq!(dry_probe.peak_depth_m, 0.0);
    }
}

#[test]
fn negative_depth_in_an_intermediate_ritter_frame_survives_recovery() {
    let case = parse_case(RITTER_CASE).unwrap();
    let runs = cases::studies(&case).unwrap().unwrap();
    let study = &runs[1].study;
    let mut reducer = AllSteps::Positivity {
        negative_depth: 0.0,
    };
    let mut faulty = initial(study);
    faulty.h[1200] = -1e-15;
    reducer.observe(study, 1, &faulty);
    reducer.observe(study, 2, &initial(study));
    let metrics = reducer.metrics();
    assert_eq!(
        (metrics[0].name.as_str(), metrics[0].value),
        ("min-depth", 1e-15)
    );
}

fn first_building_step(study: &HydraulicStudy) -> Frame {
    let mut frame = initial(study);
    // Frozen reference from the R0 Decimal and rational-arithmetic ledger.
    for at in [70, 86, 102, 118] {
        frame.h[at] = 0.26663171811622116;
    }
    for at in [73, 89, 105, 121] {
        frame.h[at] = 0.23336828188377887;
    }
    frame
}

#[test]
fn building_initial_conditions_match_the_exact_footprint_and_volume() {
    let case = parse_case(BUILDING_CASE).unwrap();
    let runs = cases::studies(&case).unwrap().unwrap();
    let study = &runs[0].study;
    assert_eq!((study.nx, study.ny), (16, 12));
    assert_eq!(study.h.iter().sum::<f64>(), 46.0);
    let roof = [71, 72, 87, 88, 103, 104, 119, 120];
    for (i, &depth) in study.h.iter().enumerate() {
        let expected = if roof.contains(&i) {
            (64.0, 0.0, 0.0)
        } else {
            (0.0, 0.25, 0.0625)
        };
        assert_eq!((study.bed[i], depth, study.qx[i]), expected);
        assert_eq!(study.qy[i], 0.0);
    }
    let mut reducer = AllSteps::new(&case).unwrap();
    reducer.observe(study, 0, &initial(study));
    reducer.observe(study, 1, &first_building_step(study));
    assert!(failures(&case, reducer).is_empty());
}

#[test]
fn building_metrics_detect_five_independent_short_lived_faults() {
    let case = parse_case(BUILDING_CASE).unwrap();
    let runs = cases::studies(&case).unwrap().unwrap();
    let study = &runs[0].study;
    let reference = first_building_step(study);
    type Fault = (u64, fn(&mut Frame), &'static str);
    let faults: [Fault; 5] = [
        (
            1,
            |frame| {
                frame.h[70] = 0.25;
                frame.h[73] = 0.25;
            },
            "first-step-flank-depth-error",
        ),
        (2, |frame| frame.h[0] -= 0.125, "volume-drift"),
        (
            2,
            |frame| {
                frame.h[0] = -0.125;
                frame.h[1] += 0.375;
            },
            "negative-depth",
        ),
        (
            2,
            |frame| {
                frame.h[71] += 2.0_f64.powi(-22);
                frame.h[0] -= 2.0_f64.powi(-22);
            },
            "roof-depth",
        ),
        (
            2,
            |frame| frame.qy[71] = -2.0_f64.powi(-22),
            "roof-discharge",
        ),
    ];
    for (step, apply, expected) in faults {
        let mut reducer = AllSteps::new(&case).unwrap();
        reducer.observe(study, 0, &initial(study));
        let mut faulty = first_building_step(study);
        apply(&mut faulty);
        if step == 2 {
            reducer.observe(study, 1, &reference);
        }
        reducer.observe(study, step, &faulty);
        reducer.observe(study, step + 1, &reference);
        assert_eq!(failures(&case, reducer), [expected]);
    }
}
