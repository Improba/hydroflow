use hydroflow_model::{
    contract::Label,
    hydraulic::{Levels, Structure, StructureOpening},
};

use super::*;

fn structure(id: &str, line: &[[Real; 2]], openings: Vec<StructureOpening>) -> Structure {
    Structure {
        id: Label::new(id).unwrap(),
        line: line.to_vec(),
        direction: None,
        openings,
        source: "Test".into(),
    }
}

fn opening(bottom_m: Option<Levels>, coefficient: Real) -> StructureOpening {
    StructureOpening {
        bottom_m,
        top_m: None,
        contraction: None,
        coefficient,
    }
}

fn with_structures(mut study: HydraulicStudy, structures: Vec<Structure>) -> HydraulicStudy {
    study.structures = structures;
    study.validate().unwrap();
    study
}

/// The uneven flood with a gated dyke across it, a skewed bridge and a wall.
fn crossed() -> HydraulicStudy {
    let gate = StructureOpening {
        top_m: Some(Levels::Along(vec![1.6, 1.7, 1.6])),
        contraction: Some(0.61),
        ..opening(None, 0.9)
    };
    let crest = opening(Some(Levels::Along(vec![1.9, 2.0, 1.9])), 0.95);
    let dyke = [[4.0, 0.0], [5.5, 5.0], [4.5, 8.0]];
    let bridge = Structure {
        direction: Some([1.0, 0.3]),
        ..structure(
            "bridge",
            &[[9.0, 8.0], [9.0, 2.0]],
            vec![opening(None, 0.8)],
        )
    };
    let structures = vec![
        structure("dyke", &dyke, vec![gate, crest]),
        structure("wall", &[[8.0, 1.0], [8.0, 3.0]], vec![]),
        bridge,
    ];
    with_structures(flood(), structures)
}

#[test]
fn threads_and_restarts_do_not_change_a_bit_with_structures() {
    let s = crossed();
    let whole = run(&s, None, Some(2), 1);
    assert_eq!(whole, run(&s, None, Some(2), 3));
    let end = whole.last().unwrap().openings.as_ref().unwrap();
    assert_eq!(end.flows.len(), 3);
    // Water crosses every opening. The bridge is walked southward, so its left is east.
    assert!(end.flows[0].volume_m3 > 0.1 && end.flows[1].volume_m3 > 0.1);
    assert!(end.flows[2].volume_m3 < -0.1, "{:?}", end.flows);
    for from in [0, 1, 2, 40, whole.len() - 2] {
        let saved = &whole[from];
        saved.validate(&s, Some(2)).unwrap();
        assert_eq!(whole[from..], run(&s, Some(saved), Some(2), 1));
    }
}

#[test]
fn a_restart_needs_the_openings_of_its_own_study() {
    let s = crossed();
    let saved = run(&s, None, None, 1).swap_remove(9);
    let refuse = |study: &HydraulicStudy, change: fn(&mut Restart)| {
        let mut state = saved.clone();
        change(&mut state);
        let error = state.validate(study, None).unwrap_err();
        assert!(error.contains("structures"), "{error}");
    };
    refuse(&s, |state| state.openings = None);
    refuse(&s, |state| {
        state.openings.as_mut().unwrap().speeds.pop();
    });
    refuse(&s, |state| {
        state.openings.as_mut().unwrap().flows.pop();
    });
    refuse(&s, |state| {
        state.openings.as_mut().unwrap().speeds[0] = Real::NAN;
    });
    refuse(&s, |state| {
        state.openings.as_mut().unwrap().flows[0].width_m += 1.0;
    });
    refuse(&flood(), |_| {});
    let mut longer = s.clone();
    longer.structures[1].line[1][1] += 0.5;
    refuse(&longer, |_| {});
}

/// A deep reservoir falls freely over a dyke. The discharge follows
/// `c (2/3)^(3/2) √g H^(3/2)`.
#[test]
fn overtopping_follows_the_free_weir_law() {
    for (foot, head) in [([20.0, 0.0], [20.0, 30.0]), ([12.0, 0.0], [27.0, 30.0])] {
        let (nx, ny, crest, coefficient) = (40, 30, 4.0, 0.9);
        let mut s = study(nx, ny, 1.0, Stop::Time(150.0));
        s.boundaries = Some(Boundaries {
            west: level(Signal::Constant(4.5)),
            east: Boundary::Outflow,
            ..Boundaries::default()
        });
        let mut s = with_structures(
            s,
            vec![structure(
                "dyke",
                &[foot, head],
                vec![opening(Some(Levels::Uniform(crest)), coefficient)],
            )],
        );
        // The line is steep, so each row crosses it once.
        let mut first = vec![0; ny];
        for face in s.face_openings().unwrap() {
            if face.axis == 0 {
                first[face.cell[1]] = face.cell[0];
            }
        }
        let east = |c: usize| c % nx >= first[c / nx];
        for c in 0..nx * ny {
            s.h[c] = if east(c) { 0.0 } else { 4.5 };
        }
        let states = run(&s, None, None, 4);
        let end = states.last().unwrap();
        let flow = end.openings.as_ref().unwrap().flows[0];
        // Level and speed well inside the reservoir, away from the drawdown of the crest.
        let c = 15 * nx + 8;
        let speed = end.qx[c].hypot(end.qy[c]) / end.h[c];
        let energy = end.h[c] - crest + speed * speed / (2.0 * 9.81);
        let length = (head[0] - foot[0]).hypot(head[1] - foot[1]);
        assert!((flow.width_m / length - 1.0).abs() < 1e-12);
        let law = length * coefficient * (2.0 * energy / 3.0).powf(1.5) * (9.81 as Real).sqrt();
        let ratio = flow.discharge_m3_s / law;
        println!("line {foot:?} to {head:?}: {ratio:.4} of the free weir law");
        assert!((ratio - 1.0).abs() < 0.03, "{ratio}");
        let peak = (states.iter())
            .map(|state| state.openings.as_ref().unwrap().flows[0].discharge_m3_s)
            .fold(0.0, Real::max);
        assert_eq!(flow.peak_m3_s, peak);
        let time = flow.peak_time_s.unwrap();
        let at = states.iter().find(|state| state.time == time).unwrap();
        assert_eq!(at.openings.as_ref().unwrap().flows[0].discharge_m3_s, peak);
    }
}

/// Two closed pools. Each loses or gains exactly what the structure reports.
#[test]
fn only_the_reported_volume_changes_sides() {
    let crest = |level| vec![opening(Some(Levels::Uniform(level)), 1.0)];
    for (openings, passes) in [(vec![], false), (crest(2.5), false), (crest(1.5), true)] {
        let mut s = study(12, 10, 1.0, Stop::Steps(80));
        let west = |c: usize| c % 12 + c / 12 < 9;
        for c in 0..120 {
            s.h[c] = if west(c) { 2.0 } else { 1.0 };
        }
        // Walked north-westward, so its left is the south-west pool.
        let dyke = structure("dyke", &[[9.5, 0.0], [0.0, 9.5]], openings);
        let s = with_structures(s, vec![dyke]);
        let pool = |h: &[Real], side: bool| -> Real {
            (0..120).filter(|&c| west(c) == side).map(|c| h[c]).sum()
        };
        let end = run(&s, None, None, 1).pop().unwrap();
        let flows = end.openings.unwrap().flows;
        let volume = flows.first().map_or(0.0, |flow| flow.volume_m3);
        assert_eq!(volume > 1.0, passes, "{volume}");
        assert!((pool(&s.h, true) - pool(&end.h, true) - volume).abs() < 1e-10);
        assert!((pool(&end.h, false) - pool(&s.h, false) - volume).abs() < 1e-10);
    }
}

/// The only water stands beside a diagonal, which reverses without changing its faces.
#[test]
fn a_reversed_line_only_changes_the_sign_of_its_discharge() {
    let flow = |line: [[Real; 2]; 2]| {
        let mut s = study(4, 4, 1.0, Stop::Steps(1));
        s.h = vec![0.0; 16];
        s.h[4 + 2] = 1.0;
        let weir = structure("weir", &line, vec![opening(None, 1.0)]);
        let s = with_structures(s, vec![weir]);
        let end = run(&s, None, None, 1).pop().unwrap();
        end.openings.unwrap().flows[0]
    };
    let (there, back) = (
        flow([[1.0, 1.0], [2.0, 2.0]]),
        flow([[2.0, 2.0], [1.0, 1.0]]),
    );
    assert_eq!(there.discharge_m3_s, -back.discharge_m3_s);
    assert_eq!(there.width_m, back.width_m);
}

/// Declared ground hides a part of a gate, as in a study whose dyke stands in its terrain.
#[test]
fn the_reported_width_leaves_out_what_the_ground_closes() {
    let mut s = study(6, 6, 1.0, Stop::Steps(1));
    for j in 0..2 {
        s.bed[6 * j + 3] = 1.0;
    }
    let gate = StructureOpening {
        top_m: Some(Levels::Uniform(1.0)),
        contraction: Some(0.6),
        ..opening(Some(Levels::Uniform(0.0)), 1.0)
    };
    let gate = structure("gate", &[[3.0, 0.0], [3.0, 6.0]], vec![gate]);
    let end = run(&with_structures(s, vec![gate]), None, None, 1)
        .pop()
        .unwrap();
    assert_eq!(end.openings.unwrap().flows[0].width_m, 4.0);
}

/// Uniform levels and the same ones along a line, in contact: no slit, no false overlap.
#[test]
fn the_engine_accepts_openings_in_contact() {
    let mut s = study(4, 6, 1.0, Stop::Steps(1));
    s.h = vec![1.0; 24];
    let gate = StructureOpening {
        top_m: Some(Levels::Along(vec![0.3, 0.3])),
        contraction: Some(1.0),
        ..opening(Some(Levels::Uniform(0.0)), 1.0)
    };
    let openings = vec![gate, opening(Some(Levels::Uniform(0.3)), 1.0)];
    let s = with_structures(
        s,
        vec![structure("deck", &[[2.0, 0.0], [2.0, 6.0]], openings)],
    );
    let end = run(&s, None, None, 1).pop().unwrap();
    assert!(
        end.openings
            .unwrap()
            .flows
            .iter()
            .all(|flow| flow.width_m == 6.0)
    );
}
