//! Checks of one accepted step: positive depths, finite fields and the mass
//! balance, both from StepInfo.inflow and from the face fluxes.

use hydroflow_engine::base::StepInfo;

use crate::case::{Case, State};

/// SOCLE-3, D3: mass to 1e-11, relative to the larger of the terms and 1 m.
pub const MASS_LIMIT: f64 = 1e-11;

pub struct Step<'a> {
    pub case: &'a Case,
    pub before: &'a State,
    pub after: &'a State,
    pub flux: [&'a [f64]; 2],
    pub dt_max: f64,
    pub info: &'a StepInfo,
}

pub fn audit(step: &Step) -> Result<(), String> {
    let Step {
        case,
        before,
        after,
        info,
        dt_max,
        ..
    } = *step;
    let [fx, fy] = step.flux;
    let sizes = [
        after.h.len() == case.nx * case.ny,
        after.u.len() == (case.nx + 1) * case.ny && fx.len() == after.u.len(),
        after.v.len() == case.nx * (case.ny + 1) && fy.len() == after.v.len(),
    ];
    if sizes.contains(&false) {
        return Err("wrong field sizes".into());
    }
    let fields = [&after.h[..], &after.u, &after.v, fx, fy];
    if fields.iter().any(|f| f.iter().any(|x| !x.is_finite())) {
        return Err("non finite h, u, v or flux".into());
    }
    if !(info.dt > 0.0 && info.dt <= dt_max && info.inflow.is_finite()) {
        return Err(format!(
            "dt {:e} for dt_max {dt_max:e}, inflow {}",
            info.dt, info.inflow
        ));
    }
    if let Some(h) = after.h.iter().find(|&&h| h < 0.0) {
        return Err(format!("negative depth {h:e}"));
    }
    let lambda = info.dt / case.dx;
    let mut inflow = 0.0;
    for j in 0..case.ny {
        for i in 0..case.nx {
            let k = j * case.nx + i;
            let w = j * (case.nx + 1) + i;
            let entering = [fx[w], -fx[w + 1], fy[k], -fy[k + case.nx]];
            let net: f64 = entering.iter().sum();
            let gross: f64 = entering.iter().map(|f| f.abs()).sum();
            let (h0, h1) = (before.h[k], after.h[k]);
            let rest = (h1 - h0 - lambda * net).abs();
            let scale = h1.max(h0).max(lambda * gross).max(1.0);
            if rest / scale > MASS_LIMIT {
                return Err(format!("mass of cell {k}: {:e}", rest / scale));
            }
            let sides = [i == 0, i + 1 == case.nx, j == 0, j + 1 == case.ny];
            inflow += sides
                .iter()
                .zip(entering)
                .filter(|(side, _)| **side)
                .map(|(_, f)| lambda * f)
                .sum::<f64>();
        }
    }
    let total0: f64 = before.h.iter().sum();
    let total1: f64 = after.h.iter().sum();
    let scale = total0.max(total1).max(1.0);
    for (name, expected) in [("StepInfo.inflow", info.inflow), ("fluxes()", inflow)] {
        let rest = (total1 - total0 - expected).abs() / scale;
        if rest > MASS_LIMIT {
            return Err(format!("global mass against {name}: {rest:e}"));
        }
    }
    Ok(())
}
