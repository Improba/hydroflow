use super::{Basin, inputs, reduction};
use std::path::Path;

#[test]
fn registered_smoke_initializer_and_final_coordinates_are_checked() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut data = inputs::Data::load(root, Basin::OnePeriod).unwrap();
    assert_eq!(data.terminal.h.len(), 10_000);
    let central = 50 * 100 + 50;
    let qy = data.study.qy[central];
    data.study.qy[central] = 0.0;
    assert!(inputs::check_fields(&data.study, Basin::OnePeriod).is_err());
    data.study.qy[central] = qy;
    data.study.bed.swap(900, 920);
    assert!(inputs::check_fields(&data.study, Basin::OnePeriod).is_err());
}

#[test]
fn all_step_volume_keeps_transient_loss_and_tracks_negative_part() {
    let mut volume = reduction::Volume::default();
    for frame in [[1.0, 3.0], [-0.5, 2.5], [1.0, 3.0]] {
        volume.observe(&frame, 0.02).unwrap();
    }
    assert_eq!(volume.drift, 0.5);
    assert_eq!(volume.negative, 0.5);
    assert!(
        reduction::Volume::default()
            .observe(&[0.0, 0.0], 0.02)
            .is_err()
    );
    assert!(volume.observe(&[f64::MAX; 2], 0.02).is_err());
}

#[test]
fn final_norm_is_area_weighted_and_detects_changed_discharge() {
    assert_eq!(
        reduction::norm(&[-0.1, 0.5], &[0.4, -0.5], 0.125).unwrap(),
        0.1875
    );
    assert!(reduction::norm(&[1.0], &[2.0, 3.0], 0.125).is_err());
}

#[test]
fn row_ripple_and_damped_radial_range_use_registered_cells_and_ticks() {
    let mut samples = reduction::Samples::default();
    let mut row = inputs::Row {
        first: 96,
        last: 102,
        tv: 0.0,
        center: 0.0,
    };
    let mut h = vec![1.0; 40000];
    let bed = vec![-0.1; 40000];
    let i = 99 * 200 + 99;
    for tick in 0..=100 {
        row.center = if tick == 100 { 1.1 } else { 1.0 };
        h[i] = if tick == 89 { 1.5 } else { 1.0 };
        h[i + 4] = 999.0; // outside the analytical mask
        samples
            .observe(Basin::Radial, tick, &row, &bed, &h)
            .unwrap();
    }
    let (amplitude, tv) = samples.finish(Basin::Radial).unwrap();
    assert_eq!(amplitude, 1.0);
    assert!((tv - 1.0).abs() < 1e-14);
}

#[test]
fn planar_centroid_uses_only_last_eleven_samples_and_rejects_gaps() {
    let mut samples = reduction::Samples::default();
    let row = inputs::Row {
        first: 10,
        last: 11,
        tv: 0.0,
        center: 1.0,
    };
    let mut h = vec![0.0; 40000];
    let bed = vec![0.0; 40000];
    assert!(samples.observe(Basin::Planar, 1, &row, &bed, &h).is_err());
    for tick in 0..=100 {
        h.fill(0.0);
        let x = if tick == 89 { 149 } else { 124 };
        for y in [99, 100] {
            for i in [x, x + 1] {
                h[y * 200 + i] = 1.0;
            }
        }
        samples
            .observe(Basin::Planar, tick, &row, &bed, &h)
            .unwrap();
    }
    let (amplitude, tv) = samples.finish(Basin::Planar).unwrap();
    assert!(amplitude < 1e-14);
    assert_eq!(tv, 0.0);
}

#[test]
fn rejects_wrong_terminal_coordinates_and_malformed_sampling_sequence() {
    let bad_coordinate = b"0.06,0.02,0.0,0.0,0.0\n";
    assert!(
        inputs::decode_terminal(bad_coordinate, Basin::OnePeriod)
            .unwrap_err()
            .contains("coordinates")
    );
    let bytes = include_bytes!("../../../../../validation/reports/gates/d1/basins/l02-rows.csv");
    for basin in [Basin::Planar, Basin::Radial] {
        assert_eq!(inputs::decode_rows(bytes, basin).unwrap().len(), 101);
    }
    let off_time =
        std::str::from_utf8(bytes)
            .unwrap()
            .replacen("planar,0,0.0,", "planar,0,0.1,", 1);
    assert!(inputs::decode_rows(off_time.as_bytes(), Basin::Planar).is_err());
    let bad_mask = std::str::from_utf8(bytes)
        .unwrap()
        .replacen("90,159,", "160,159,", 1);
    assert!(inputs::decode_rows(bad_mask.as_bytes(), Basin::Planar).is_err());
}

#[test]
fn paired_case_rejects_mismatched_registered_setup() {
    let source = include_str!(
        "../../../../../validation/cases/l02-thacker-dix-periodes-invariants/case.toml"
    );
    let mut case: crate::model::Case = toml::from_str(source).unwrap();
    inputs::check_setup(&case, super::L02).unwrap();
    case.setup
        .as_mut()
        .unwrap()
        .insert("cells_x".into(), 199.into());
    assert!(inputs::check_setup(&case, super::L02).is_err());
}

#[test]
fn rejects_both_inactive_momenta_even_at_the_cutoff() {
    let mut frame = super::super::Frame {
        h: vec![0.0, 1e-6, 1.1e-6],
        qx: vec![0.0, 0.0, 1.0],
        qy: vec![0.0, 0.0, -1.0],
    };
    reduction::check_inactive(&frame, 1e-6).unwrap();
    frame.qx[0] = -0.0;
    assert!(reduction::check_inactive(&frame, 1e-6).is_err());
    frame.qx[0] = 0.0;
    frame.qy[1] = 1e-12;
    assert!(reduction::check_inactive(&frame, 1e-6).is_err());
}

#[test]
#[ignore = "requires locally regenerated, hash-locked L02 initial and terminal fields"]
fn local_ten_period_fields_match_analytical_initial_state_and_locked_terminal_grid() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for basin in [Basin::Planar, Basin::Radial] {
        let data = inputs::Data::load(root, basin).unwrap();
        assert_eq!(data.study.h.len(), 40000);
        assert_eq!(data.terminal.h.len(), 40000);
        assert_eq!(data.rows.len(), 101);
    }
}

#[test]
fn accurate_volume_is_independent_of_large_cell_order() {
    // At 2^53 a linear reduction rounds each of the following unit increments away.
    let large = 2.0_f64.powi(53);
    let mut volume = reduction::Volume::default();
    volume.observe(&[large, 1.0, 1.0, 1.0, 1.0], 1.0).unwrap();
    volume.observe(&[1.0, 1.0, 1.0, 1.0, large], 1.0).unwrap();
    assert_eq!(volume.drift, 0.0);
}
