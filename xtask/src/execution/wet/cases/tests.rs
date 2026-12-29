use super::*;

pub(super) fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

pub(super) fn fixture(id: &str) -> (Case, Vec<StudyRun>, Vec<Frame>) {
    let path = root().join("validation/cases").join(id).join("case.toml");
    let case = crate::model::parse_case(&std::fs::read_to_string(path).unwrap()).unwrap();
    let runs = studies(&case).unwrap().unwrap();
    let frames = runs
        .iter()
        .map(|r| Frame {
            h: r.study.h.clone(),
            qx: r.study.qx.clone(),
            qy: r.study.qy.clone(),
        })
        .collect();
    (case, runs, frames)
}

#[test]
fn registered_initial_conditions() {
    let (_, runs, _) = fixture(LAKE);
    let s = &runs[0].study;
    assert_eq!(s.stop, Stop::Steps(200));
    for (bed, h) in s.bed.iter().zip(&s.h) {
        assert!((bed + h - 2.0).abs() < 4e-16);
    }
    let (_, runs, _) = fixture(DISK);
    let s = &runs[0].study;
    assert_eq!(s.h.iter().filter(|h| **h == 2.0).count(), 1264);
    assert_eq!(s.h[49 * s.nx + 69], 2.0);
    assert_eq!(s.h[49 * s.nx + 70], 0.5);

    let (_, runs, _) = fixture(WAVE);
    let s = &runs[0].study;
    // Independent composite Simpson integral on [7,7.1] with 1024 panels.
    assert!((s.h[70] - 1.1993353285806727).abs() < 5e-15);
    assert!((s.qx[70] - 0.7147866992437014).abs() < 5e-15);
    assert_eq!(runs[1].study.qy[70 * 4], s.qx[70]);
    assert_eq!(runs[1].study.qx[70 * 4], 0.0);

    let (_, runs, _) = fixture(VORTEX);
    let s = &runs[0].study;
    // The full integral over a quadrant follows from separated sine integrals.
    let mut total = 0.0;
    for j in 0..s.ny / 4 {
        for i in 0..s.nx {
            total += s.qx[j * s.nx + i] * s.dx * s.dy;
        }
    }
    let u = 0.2 * libm::sqrt(9.81);
    assert!((total - u * 400.0 / (PI * PI)).abs() < 2e-14);
}

#[test]
fn stoker_worst_row_of_either_orientation_and_longitudinal_component() {
    let (case, runs, mut frames) = fixture(STOKER);
    let profile = metrics::reference(root(), &case, 0, &runs[0].study).unwrap();
    for (k, [h, q]) in profile.into_iter().enumerate() {
        for j in 0..4 {
            frames[0].h[j * 400 + k] = h;
            frames[0].qx[j * 400 + k] = q;
            frames[1].h[k * 4 + j] = h;
            frames[1].qy[k * 4 + j] = q;
        }
    }
    frames[1].h[399 * 4 + 3] += 1.0;
    frames[0].qx[3 * 400 + 76] += 2.0;
    frames[1].qx[12] = 300.0;
    let m = final_metrics(root(), &case, &runs, &frames).unwrap();
    assert!((m[0].value - 0.025).abs() < 1e-16);
    assert!((m[1].value - 0.05).abs() < 1e-16);

    let (case, runs, mut frames) = fixture(TRANSPOSE);
    assert_eq!(
        final_metrics(root(), &case, &runs, &frames).unwrap()[0].value,
        0.0
    );
    frames[1].h[17] += 1.0;
    assert!((final_metrics(root(), &case, &runs, &frames).unwrap()[0].value - 1.0).abs() < 2e-16);
}

#[test]
fn wave_uses_each_grid_reference_and_limits_on_either_pair() {
    let (case, runs, mut frames) = fixture(WAVE);
    for (level, error) in [0.25, 0.5, 0.125].into_iter().enumerate() {
        let s = &runs[level * 2].study;
        let profile = metrics::reference(root(), &case, level, s).unwrap();
        for (i, [h, _]) in profile.into_iter().enumerate() {
            for j in 0..4 {
                frames[level * 2].h[j * s.nx + i] = h;
                frames[level * 2 + 1].h[i * 4 + j] = h;
            }
        }
        frames[level * 2 + 1].h[3] += error / s.dx;
    }
    let m = final_metrics(root(), &case, &runs, &frames)
        .unwrap()
        .remove(0);
    assert_eq!(m.grids, [200, 400, 800]);
    assert_eq!(m.errors, [0.25, 0.5, 0.125]);
    assert!((m.value + 1.0).abs() < 1e-14);
    assert!((m.adjacent_orders[1] - 2.0).abs() < 1e-14);
}

#[test]
fn steady_vortex_integrates_three_distinct_error_series() {
    let (case, runs, mut frames) = fixture(VORTEX);
    for (level, (run, f)) in runs.iter().zip(&mut frames).enumerate() {
        let area = run.study.dx * run.study.dy;
        f.h[23] += [1.0, 0.25, 0.125][level] / area;
        f.qx[0] += [2.0, 1.0, 0.25][level] / area;
        f.qy[19] += [4.0, 1.0, 2.0][level] / area;
    }
    let m = final_metrics(root(), &case, &runs, &frames).unwrap();
    for (metric, expected) in m
        .iter()
        .zip([[1., 0.25, 0.125], [2., 1., 0.25], [4., 1., 2.]])
    {
        assert_eq!(metric.grids, [16, 32, 64]);
        for (a, b) in metric.errors.iter().zip(expected) {
            assert!((a - b).abs() < 1e-14);
        }
    }
    assert!((m[2].value + 1.0).abs() < 1e-14);
    frames[1].qy.clear();
    assert!(final_metrics(root(), &case, &runs, &frames).is_err());
}
