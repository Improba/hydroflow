use super::*;
use hydroflow_model::hydraulic::{Boundary, Signal, Stop};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn case(id: &str) -> Case {
    let path = root().join(format!("validation/cases/{id}/case.toml"));
    toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn registered_studies_rotate_fields_and_boundaries_and_use_physical_outlet_stage() {
    for (id, time, q, stage) in [
        (SUBCRITICAL, 400.0, 4.42, Some(2.0)),
        (TRANSCRITICAL, 100.0, 1.53, None),
        (SHOCK, 700.0, 0.18, Some(0.33)),
        (MACDONALD, 600.0, 2.0, Some(2.8787086154153934)),
    ] {
        let case = case(id);
        let inputs = inputs::Inputs::load(root(), &case).unwrap();
        let x = inputs.study(true).study;
        let y = inputs.study(false).study;
        x.validate().unwrap();
        y.validate().unwrap();
        assert_eq!((x.nx, x.ny, y.nx, y.ny), (200, 4, 4, 200));
        assert_eq!(x.stop, Stop::Time(time));
        assert_eq!(x.stop, y.stop);
        for row in 0..4 {
            for i in 0..200 {
                let (a, b) = (200 * row + i, 4 * i + row);
                assert_eq!(
                    (x.h[a], x.bed[a], x.qx[a], x.qy[a]),
                    (y.h[b], y.bed[b], y.qy[b], y.qx[b])
                );
                assert_eq!(x.qy[a], 0.0);
                if id == MACDONALD {
                    assert_eq!([x.h[a], x.qx[a]], inputs.reference[i]);
                } else {
                    assert_eq!(x.qx[a], 0.0);
                    assert_eq!(x.h[a] == 0.0, id == TRANSCRITICAL && i >= 80);
                }
            }
        }
        let bx = x.boundaries.unwrap();
        let by = y.boundaries.unwrap();
        assert_eq!(
            bx.west,
            Boundary::Discharge {
                inflow_m2_s: Signal::Constant(q),
                tangent_m_s: Signal::Constant(0.0)
            }
        );
        assert_eq!(bx.west, by.south);
        assert_eq!(bx.east, by.north);
        assert_eq!(
            [bx.north, bx.south, by.west, by.east],
            [
                Boundary::Wall,
                Boundary::Wall,
                Boundary::Wall,
                Boundary::Wall
            ]
        );
        assert_eq!(
            bx.east,
            stage.map_or(Boundary::Outflow, |v| Boundary::Level {
                stage_m: Signal::Constant(v),
                tangent_m_s: Signal::Constant(0.0)
            })
        );
        if id == MACDONALD {
            assert_ne!(x.bed[199], 0.0);
            assert_eq!(x.manning.unwrap().default.n, 0.0328);
        } else {
            assert!(x.manning.is_none());
            assert_eq!(x.bed[80], 0.2 - 0.05 * 0.0625_f64.powi(2));
        }
    }
}

#[test]
fn jump_face_excludes_crest_and_chooses_first_positive_maximum() {
    let depths = [1., 1., 20., 21., 20., 21.];
    assert_eq!(jump_position(6, 5., 10., |i| depths[i]).unwrap(), 15.);
    assert_eq!(jump_position(6, 5., 0., |i| depths[i]).unwrap(), 10.);
    assert!(jump_position(6, 5., 0., |i| 10. - i as f64).is_err());
}

#[test]
fn transverse_rows_and_both_orientations_contribute_independently_to_maxima() {
    let case = case(TRANSCRITICAL);
    let inputs = inputs::Inputs::load(root(), &case).unwrap();
    let mut metrics = Metrics::new(&case).unwrap();
    for along_x in [true, false] {
        let study = inputs.study(along_x).study;
        let mut frame = Frame {
            h: vec![0.0; 800],
            qx: vec![0.0; 800],
            qy: vec![0.0; 800],
        };
        let longitudinal = if along_x {
            &mut frame.qx
        } else {
            &mut frame.qy
        };
        for row in 0..4 {
            for (i, &[h, q]) in inputs.reference.iter().enumerate() {
                let at = if along_x { 200 * row + i } else { 4 * i + row };
                frame.h[at] = h + if !along_x && row == 3 && i < 2 {
                    1.0
                } else {
                    0.0
                };
                longitudinal[at] = if along_x && row == 2 && i == 199 {
                    -q
                } else {
                    q
                };
            }
        }
        metrics.observe(&study, &frame, &inputs).unwrap();
    }
    assert_eq!(metrics.l1, 0.25);
    assert_eq!(metrics.q_deviation.unwrap(), 3.06);
    let target = metrics.outlet_froude.unwrap();
    assert!((target.worst.unwrap() + target.value).abs() < 1e-14);
}

#[test]
fn refuses_substituted_setup_and_reference() {
    let mut changed = case(MACDONALD);
    changed.reference.files[0].path = case(SHOCK).reference.files[0].path.clone();
    assert!(inputs::Inputs::load(root(), &changed).is_err());
    let mut changed = case(SHOCK);
    changed
        .setup
        .as_mut()
        .unwrap()
        .insert("final_time_s".into(), 5.0.into());
    assert!(inputs::Inputs::load(root(), &changed).is_err());
}
