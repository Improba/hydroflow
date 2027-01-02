//! An abrupt wave on a flat bed without friction, sent back by a wall. The exact levels are known.
//!
//! wall_reflection SCHEME DX BEHIND AHEAD END [OUT]
//! SCHEME: first | second | staggered
//! Water of depth BEHIND runs into still water of depth AHEAD. It starts 600 m before the east
//! wall, and nothing from the west side reaches that wall before END in the cases we use.
//! Prints the largest excess over the exact depths, before and after the wall is reached.
//! The first includes the start, where a sharp step is laid on the cells.
//! OUT receives every state as little-endian f64: time, depths, discharges, face speeds.

use hydroflow_engine::solver2d::integrate_threaded_with_workers;
use hydroflow_model::hydraulic::{HydraulicStudy, Scheme, Stop};
use std::{env, error::Error, fs};

const G: f64 = 9.81;
const LENGTH: f64 = 4000.0;
const TO_WALL: f64 = 600.0;

/// Depth left at rest behind the reflected shock: the two jump relations, solved by bisection.
fn reflected(h: f64, u: f64) -> f64 {
    let (mut low, mut high) = (h, 20.0 * h);
    for _ in 0..200 {
        let mid = 0.5 * (low + high);
        if u * u > G * (mid - h).powi(2) * (mid + h) / (2.0 * mid * h) {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [scheme, dx, behind, ahead, end, rest @ ..] = &args[..] else {
        return Err("usage: wall_reflection SCHEME DX BEHIND AHEAD END [OUT]".into());
    };
    let (dx, behind, ahead): (f64, f64, f64) = (dx.parse()?, behind.parse()?, ahead.parse()?);
    let nx = (LENGTH / dx).round() as usize;
    let moving = ((LENGTH - TO_WALL) / dx).round() as usize;
    let speed = (behind - ahead) * (G * (behind + ahead) / (2.0 * behind * ahead)).sqrt();
    let top = reflected(behind, speed);
    let fill = |left: f64, right: f64| (0..nx).map(move |i| if i < moving { left } else { right });
    let study = HydraulicStudy {
        schema_version: 1,
        nx,
        ny: 1,
        dx,
        dy: dx,
        gravity: G,
        cfl: 0.8,
        dry_depth: 1e-6,
        bed: vec![0.0; nx],
        h: fill(behind, ahead).collect(),
        qx: fill(behind * speed, 0.0).collect(),
        qy: vec![0.0; nx],
        manning: None,
        scheme: Some(match scheme.as_str() {
            "first" => Scheme::FirstOrder {},
            "second" => Scheme::SecondOrder { enrichment: None },
            "staggered" => Scheme::Staggered {},
            other => return Err(format!("unknown scheme {other}").into()),
        }),
        boundaries: None,
        structures: vec![],
        division: None,
        stop: Stop::Time(end.parse()?),
    };
    study.validate()?;
    let (mut before, mut after, mut at_wall) = (f64::MIN, f64::MIN, f64::MIN);
    let (mut steps, mut bytes) = (0, Vec::new());
    integrate_threaded_with_workers(
        &study,
        None,
        None,
        1,
        |step, time, [h, q, _], _, extra, _| {
            let most = h.iter().copied().fold(f64::MIN, f64::max);
            if h[nx - 1] <= 1.001 * ahead {
                before = before.max(most - behind);
            } else {
                after = after.max(most - top);
                at_wall = at_wall.max(h[nx - 1] - top);
            }
            if !rest.is_empty() {
                let faces = extra
                    .save_faces()
                    .map_or(vec![f64::NAN; nx + 1], |[u, _]| u);
                let row = [time]
                    .into_iter()
                    .chain(h.iter().chain(q).copied())
                    .chain(faces);
                bytes.extend(row.flat_map(f64::to_le_bytes));
            }
            steps = step;
            Ok(true)
        },
    )?;
    if let Some(out) = rest.first() {
        fs::write(out, bytes)?;
    }
    println!(
        "{scheme} dx={dx} steps={steps} exact_m={top:.3} excess_before_m={before:.3} excess_after_m={after:.3} excess_at_wall_m={at_wall:.3}"
    );
    Ok(())
}
