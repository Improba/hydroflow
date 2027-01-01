//! Run the pinned production D1 solver for the fixed, closed one-step study.

use hydroflow_engine::solver2d::solve;
use hydroflow_model::hydraulic::{HydraulicStudy, Stop};

fn main() -> Result<(), String> {
    let (nx, ny) = (8, 4);
    let mut study = HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx: 1.0,
        dy: 1.0,
        gravity: 1.0,
        cfl: 0.9,
        dry_depth: 1e-6,
        bed: vec![0.0; nx * ny],
        h: Vec::with_capacity(nx * ny),
        qx: Vec::with_capacity(nx * ny),
        qy: Vec::with_capacity(nx * ny),
        manning: None,
        scheme: None,
        boundaries: None,
        structures: vec![],
        stop: Stop::Steps(1),
    };
    for j in 0..ny {
        for i in 0..nx {
            study.h.push(1.0 + 0.02 * i as f64 + 0.01 * j as f64);
            study.qx.push(0.04 * (i as f64 - 3.0));
            study.qy.push(0.03 * (j as f64 - 1.0));
        }
    }

    // Unit density and flat bed with no sources give wall impulse = momentum change.
    let cell_area = study.dx * study.dy;
    let mut initial_momentum = None;
    let mut report = None;
    solve(&study, |step, time, h, qx, qy| {
        let momentum = [
            qx.iter().sum::<f64>() * cell_area,
            qy.iter().sum::<f64>() * cell_area,
        ];
        match step {
            0 if time == 0.0 && initial_momentum.is_none() => initial_momentum = Some(momentum),
            1 if time.is_finite() && time > 0.0 && report.is_none() => {
                let [px, py] = initial_momentum.ok_or("missing initial state")?;
                let [ix, iy] = [momentum[0] - px, momentum[1] - py];
                if !h.iter().chain(qx).chain(qy).all(|value| value.is_finite())
                    || !ix.is_finite()
                    || !iy.is_finite()
                {
                    return Err("nonfinite D1 observation".into());
                }
                report = Some(format!(
                    "{{\"dt\":{time},\"h\":{h:?},\"qx\":{qx:?},\"qy\":{qy:?},\
                     \"impulse_x\":{ix},\"impulse_y\":{iy}}}"
                ));
            }
            _ => {
                return Err(format!(
                    "unexpected D1 observation at step {step}, t={time}"
                ));
            }
        }
        Ok(())
    })?;
    println!("{}", report.ok_or("missing completed D1 observation")?);
    Ok(())
}
