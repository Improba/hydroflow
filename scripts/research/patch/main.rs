//! Isolated U4 dispatcher. A disabled run retains the complete D1 cell state.

mod columns;
mod output;
mod profiles;
mod propagation;

use hydroflow_engine::solver2d::integrate;
use hydroflow_model::hydraulic::{HydraulicStudy, Stop};
use std::path::Path;

pub const DX: f64 = 1.0 / 16.0;
pub const DT: f64 = 1.0 / 32.0;
pub type Profile = [f64; 4];

fn hydrostatic_step(study: &HydraulicStudy) -> Result<(), String> {
    let mut result = None;
    integrate(
        study,
        None,
        None,
        |step, time, depth, east, north, balance| {
            if step == 0 {
                if time != 0.0 || depth != study.h || east != study.qx || north != study.qy {
                    return Err("Hydrostatic projection altered the initial state".into());
                }
                return Ok(true);
            }
            if step != 1 || balance.inflow_m3 != 0.0 || balance.outflow_m3 != 0.0 {
                return Err("Expected one closed D1 step".into());
            }
            let impulse = |q: &[f64], initial: &[f64]| {
                q.iter().zip(initial).map(|(a, b)| a - b).sum::<f64>() * study.dx * study.dy
            };
            let x = impulse(east, &study.qx);
            let y = impulse(north, &study.qy);
            result = Some(format!(
                r#"{{"dt":{time},"h":{depth:?},"qx":{east:?},"qy":{north:?},"impulse_x":{x},"impulse_y":{y}}}"#
            ));
            Ok(false)
        },
    )?;
    println!("{}", result.ok_or("Missing accepted update")?);
    Ok(())
}

fn disabled_case() -> HydraulicStudy {
    let (nx, ny) = (8, 4);
    let field = |f: fn(f64, f64) -> f64| {
        (0..nx * ny)
            .map(|cell| f((cell % nx) as f64, (cell / nx) as f64))
            .collect()
    };
    HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx: 1.0,
        dy: 1.0,
        gravity: 1.0,
        dry_depth: 1e-6,
        cfl: 0.9,
        bed: vec![0.0; nx * ny],
        h: field(|i, j| 1.0 + i * 0.02 + j * 0.01),
        qx: field(|i, _| (i - 3.0) * 0.04),
        qy: field(|_, j| (j - 1.0) * 0.03),
        manning: None,
        scheme: None,
        boundaries: None,
        structures: vec![],
        stop: Stop::Steps(1),
    }
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd] if cmd == "disabled" => hydrostatic_step(&disabled_case()),
        [cmd] if cmd == "transfers" => {
            println!("{}", profiles::sign_report());
            Ok(())
        }
        [cmd, geometry, layout, shear, path] if cmd == "wave" => {
            let signed = match shear.as_str() {
                "unknown" => None,
                value => Some(value.parse::<f64>().map_err(|error| error.to_string())?),
            };
            profiles::check_shear(signed).map_err(|error| error.to_string())?;
            if !matches!(geometry.as_str(), "O" | "W")
                || !matches!(layout.as_str(), "two" | "four" | "first" | "second")
            {
                return Err("Unsupported U4 configuration".into());
            }
            propagation::run(geometry, layout, Path::new(path), signed)
                .map_err(|error| error.to_string())
        }
        _ => Err("Use disabled, transfers, or wave GEOMETRY LAYOUT SIGNED_SHEAR DIRECTORY".into()),
    }
}
