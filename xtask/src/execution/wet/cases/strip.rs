use super::{L01, Setup, Stop, StudyRun, WAVE, grid};

pub(super) fn strips(setup: &Setup, case_id: &str) -> Result<Vec<StudyRun>, String> {
    let wave = case_id == WAVE;
    let grids = if wave || case_id == L01 {
        setup.counts("cells_along")?
    } else {
        vec![setup.count("cells_along")?]
    };
    let families: &[&str] = if case_id == L01 {
        &["stoker", "ritter"]
    } else {
        &[""]
    };
    let mut runs = Vec::new();
    for family in families {
        append_series(&mut runs, setup, &grids, family, wave)?;
    }
    Ok(runs)
}

fn append_series(
    runs: &mut Vec<StudyRun>,
    setup: &Setup,
    grids: &[usize],
    family: &str,
    wave: bool,
) -> Result<(), String> {
    let rows = setup.count("rows_across")?;
    let length = setup.number("domain_length_m")?;
    let parameter = |key: &str| {
        if family.is_empty() {
            setup.number(key)
        } else {
            setup.number(&format!("{family}_{key}"))
        }
    };
    let time = parameter("final_time_s")?;
    for &n in grids {
        let dx = length / n as f64;
        let profile: Vec<[f64; 2]> = if wave {
            let h0 = setup.number("param_h0_m")?;
            let a = setup.number("param_a")?;
            let xc = setup.number("param_xc_m")?;
            let w = setup.number("param_w_m")?;
            let g = setup.number("gravity_m_s2")?;
            (0..n)
                .map(|k| wave_mean((k as f64 + 0.5) * dx, dx, h0, a, xc, w, g))
                .collect()
        } else {
            let dam = parameter("dam_position_m")?;
            let left = parameter("depth_left_m")?;
            let right = parameter("depth_right_m")?;
            (0..n)
                .map(|k| {
                    [
                        if (k as f64 + 0.5) * dx < dam {
                            left
                        } else {
                            right
                        },
                        0.0,
                    ]
                })
                .collect()
        };
        for axis in ["x", "y"] {
            let along_x = axis == "x";
            let shape = if along_x { [n, rows] } else { [rows, n] };
            runs.push(grid(
                setup,
                shape,
                dx,
                Stop::Time(time),
                if family.is_empty() {
                    format!("{axis}-{n}")
                } else {
                    format!("{family}-{axis}-{n}")
                },
                |i, j| {
                    let [h, q] = profile[if along_x { i } else { j }];
                    if along_x {
                        [0.0, h, q, 0.0]
                    } else {
                        [0.0, h, 0.0, q]
                    }
                },
            )?);
        }
    }
    Ok(())
}

// Eight-point Gauss-Legendre on one smooth cell, with symmetric nodes
// and weights for the average over [-1,1]. Integrate the perturbation
// separately to preserve the uniform background in the far field. The
// R0 order certificate bounds the quadrature remainder on these grids.
fn wave_mean(center: f64, dx: f64, h0: f64, a: f64, xc: f64, w: f64, g: f64) -> [f64; 2] {
    let rule = [
        (0.1834346424956498, 0.362683783378362),
        (0.525532409916329, 0.3137066458778873),
        (0.7966664774136267, 0.2223810344533745),
        (0.9602898564975363, 0.1012285362903763),
    ];
    let c0 = libm::sqrt(g * h0);
    let mut dh = 0.0;
    let mut q = 0.0;
    for (node, weight) in rule {
        for sign in [-1.0, 1.0] {
            let s = (center + sign * dx * node / 2.0 - xc) / w;
            let delta = h0 * a * libm::exp(-s * s);
            let h = h0 + delta;
            let velocity = 2.0 * g * delta / (libm::sqrt(g * h) + c0);
            dh += 0.5 * weight * delta;
            q += 0.5 * weight * h * velocity;
        }
    }
    [h0 + dh, q]
}
