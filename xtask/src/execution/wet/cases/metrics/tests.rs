use super::super::tests::{fixture, root};
use super::*;

// Cross-check each run against the physical face at 5 m, independently of
// the parameter names, profile builder, family labels and captured trace.
#[test]
fn dam_breaks_start_at_the_registered_depths_in_every_row() {
    for case_id in [A06, A06_INVARIANTS, L01] {
        let (_, runs, _) = fixture(case_id);
        assert_eq!(runs.len(), if case_id == L01 { 20 } else { 2 });
        for (index, run) in runs.iter().enumerate() {
            let study = &run.study;
            let n = if case_id == L01 {
                [200, 400, 800, 1600, 3200][(index / 2) % 5]
            } else {
                400
            };
            let along_x = index % 2 == 0;
            let shape = if along_x { (n, 4) } else { (4, n) };
            assert_eq!((study.nx, study.ny), shape);
            assert_eq!((study.dx, study.dy), (10.0 / n as f64, 10.0 / n as f64));
            assert_eq!(study.stop, Stop::Time(6.0));
            assert_eq!(
                (study.gravity, study.cfl, study.dry_depth),
                (9.81, 0.9, 1e-6)
            );
            let right = if case_id == L01 && index < 10 {
                0.001
            } else {
                0.0
            };
            for at in 0..study.h.len() {
                let k = if along_x {
                    at % study.nx
                } else {
                    at / study.nx
                };
                assert_eq!(study.h[at], if k < n / 2 { 0.005 } else { right });
                assert_eq!((study.qx[at], study.qy[at], study.bed[at]), (0.0, 0.0, 0.0));
            }
        }
    }
}

fn set_profile(fields: &mut [Frame], profile: &[[f64; 2]]) {
    let n = profile.len();
    for (k, &[h, q]) in profile.iter().enumerate() {
        for row in 0..4 {
            fields[0].h[n * row + k] = h;
            fields[0].qx[n * row + k] = q;
            fields[1].h[4 * k + row] = h;
            fields[1].qy[4 * k + row] = q;
        }
    }
}

#[test]
fn ritter_detects_a_single_bad_cell_in_either_orientation() {
    let (case, runs, mut frames) = fixture(A06);
    let profile = reference(root(), &case, 0, &runs[0].study).unwrap();
    // Independently check the cell means against the constant left and dry right states.
    assert!((profile[0][0] - 0.005).abs() < 2e-18);
    assert_eq!(profile.last().unwrap(), &[0.0, 0.0]);
    set_profile(&mut frames, &profile);
    frames[1].h[301 * 4 + 3] += 1.0;
    frames[0].qx[2 * 400 + 328] += 2.0;
    let metrics = evaluate(root(), &case, &runs, &frames).unwrap();
    assert!((metrics[0].value - 0.025).abs() < 1e-16);
    assert!((metrics[1].value - 0.05).abs() < 1e-16);
    let (case, runs, mut frames) = fixture(A06_INVARIANTS);
    frames[1].h[301 * 4 + 3] = 0.1;
    let metric = evaluate(root(), &case, &runs, &frames).unwrap().remove(0);
    assert_eq!(metric.name, "transposition");
    assert_eq!(metric.value, 0.1);
}

#[test]
fn dam_break_order_reports_the_worst_of_four_pairs_for_each_family() {
    let (mut case, runs, mut frames) = fixture(L01);
    let wanted = [
        [0.25, 1.0, 0.5, 0.25, 0.125], // Lowest order on first pair.
        [1.0, 0.5, 0.25, 0.125, 0.25], // Lowest order on last pair.
    ];
    for (p, fields) in frames.chunks_exact_mut(2).enumerate() {
        let s = &runs[2 * p].study;
        let profile = reference(root(), &case, p, s).unwrap();
        set_profile(fields, &profile);
        // Alternate the worst orientation and use only its last row.
        let error = wanted[p / 5][p % 5];
        let axis = p % 2;
        let at = if axis == 0 { s.nx * 3 + 12 } else { 12 * 4 + 3 };
        fields[axis].h[at] += error / s.dx;
    }
    let metrics = evaluate(root(), &case, &runs, &frames).unwrap();
    for (index, name) in ["order-depth-stoker", "order-depth-ritter"]
        .into_iter()
        .enumerate()
    {
        assert_eq!(metrics[index].name, name);
        assert_eq!(metrics[index].grids, [200, 400, 800, 1600, 3200]);
        assert_eq!(metrics[index].errors, wanted[index]);
        assert_eq!(metrics[index].adjacent_orders.len(), 4);
    }
    assert!((metrics[0].value + 2.0).abs() < 1e-14);
    assert!((metrics[1].value + 1.0).abs() < 1e-14);

    // The 200-cell Ritter reference has the right shape and time for Stoker.
    // Even when the swapped file and its SHA match, it is the wrong solution.
    case.reference.files.swap(0, 5);
    assert!(
        matches!(evaluate(root(),&case,&runs,&frames),Err(e) if e.contains("expected stoker reference"))
    );
}
