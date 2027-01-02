//! Translate registered fixtures into independent scientific studies.

mod building;
mod metrics;
mod strip;
#[cfg(test)]
mod tests;

use super::{Frame, MetricValue, StudyRun};
use crate::model::Case;
use hydroflow_model::hydraulic::{HydraulicStudy, Manning, Roughness, Stop};
use std::f64::consts::PI;
use std::path::Path;

pub(super) use building::Building;

pub(super) const LAKE: &str = "a01-lac-au-repos-immerge";
pub(super) const LAKE_ISLAND: &str = "a02-lac-au-repos-ile";
pub(super) const DISK: &str = "a04-symetries";
pub(super) const STOKER: &str = "a05-rupture-fond-mouille";
pub(super) const TRANSPOSE: &str = "a05-rupture-fond-mouille-invariants";
pub(super) const A06: &str = "a06-rupture-fond-sec";
pub(super) const A06_INVARIANTS: &str = "a06-rupture-fond-sec-invariants";
pub(super) const WAVE: &str = "a12-onde-simple";
pub(super) const L01: &str = "l01-convergence-ruptures";
pub(super) const L09: &str = "l09-batiment-isole";
const VORTEX: &str = "l10-manufactured-vortex";

pub(super) struct Setup<'a>(pub(super) &'a toml::Table);

impl Setup<'_> {
    fn gravity(&self) -> Result<f64, String> {
        if self.0.contains_key("gravity_m_s2") {
            self.number("gravity_m_s2")
        } else {
            Ok(9.81)
        }
    }

    pub(super) fn number(&self, key: &str) -> Result<f64, String> {
        self.0
            .get(key)
            .and_then(toml::Value::as_float)
            .filter(|v| v.is_finite())
            .ok_or_else(|| format!("missing finite setup parameter {key}"))
    }

    pub(super) fn count(&self, key: &str) -> Result<usize, String> {
        self.0
            .get(key)
            .and_then(toml::Value::as_integer)
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| *n > 0)
            .ok_or_else(|| format!("invalid positive setup count {key}"))
    }

    fn counts(&self, key: &str) -> Result<Vec<usize>, String> {
        self.0
            .get(key)
            .and_then(toml::Value::as_array)
            .ok_or_else(|| format!("missing setup sequence {key}"))?
            .iter()
            .map(|n| {
                n.as_integer()
                    .and_then(|x| usize::try_from(x).ok())
                    .filter(|x| *x > 0)
                    .ok_or_else(|| format!("invalid grid count in {key}"))
            })
            .collect()
    }
}

// Flat, cell-centered fields in the study interchange order. All six registered
// geometries use square cells, slip walls and a uniform gravitational constant.
fn grid(
    setup: &Setup,
    shape: [usize; 2],
    dx: f64,
    stop: Stop,
    label: String,
    mut cell: impl FnMut(usize, usize) -> [f64; 4],
) -> Result<StudyRun, String> {
    let [nx, ny] = shape;
    let count = nx.checked_mul(ny).ok_or("fixture too large")?;
    let gravity = setup.gravity()?;
    let mut study = HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx,
        dy: dx,
        gravity,
        cfl: setup.number("cfl")?,
        dry_depth: setup.number("dry_depth_threshold_m")?,
        bed: Vec::with_capacity(count),
        h: Vec::with_capacity(count),
        qx: Vec::with_capacity(count),
        qy: Vec::with_capacity(count),
        structures: vec![],
        division: None,
        stop,
        manning: None,
        scheme: None,
        boundaries: None,
    };
    for j in 0..ny {
        for i in 0..nx {
            let [bed, h, qx, qy] = cell(i, j);
            study.bed.push(bed);
            study.h.push(h);
            study.qx.push(qx);
            study.qy.push(qy);
        }
    }
    study.validate().map_err(|e| e.to_string())?;
    Ok(StudyRun { label, study })
}

pub(super) fn studies(case: &Case) -> Result<Option<Vec<StudyRun>>, String> {
    if !matches!(
        case.id.as_str(),
        LAKE | LAKE_ISLAND
            | DISK
            | STOKER
            | TRANSPOSE
            | A06
            | A06_INVARIANTS
            | WAVE
            | L01
            | L09
            | VORTEX
    ) {
        return Ok(None);
    }
    let setup = Setup(case.setup.as_ref().ok_or("missing case setup")?);
    let runs = match case.id.as_str() {
        LAKE | LAKE_ISLAND | DISK => vec![square(&setup, &case.id)?],
        STOKER | TRANSPOSE | A06 | A06_INVARIANTS | WAVE | L01 => strip::strips(&setup, &case.id)?,
        L09 => vec![Building::new(&setup)?.study(&setup)?],
        VORTEX => setup
            .counts("cells_per_side")?
            .into_iter()
            .map(|n| vortex(&setup, n))
            .collect::<Result<_, _>>()?,
        _ => unreachable!(),
    };
    Ok(Some(runs))
}

fn square(setup: &Setup, id: &str) -> Result<StudyRun, String> {
    let nx = setup.count("cells_x")?;
    let ny = setup.count("cells_y")?;
    let dx = setup.number("cell_size_m")?;
    let stop = Stop::Steps(setup.count("steps")? as u64);
    let label = format!("square-{nx}");
    if matches!(id, LAKE | LAKE_ISLAND) {
        let surface = setup.number("initial_surface_m")?;
        grid(setup, [nx, ny], dx, stop, label, |i, j| {
            let x = (i as f64 + 0.5) * dx;
            let y = (j as f64 + 0.5) * dx;
            let bed = lake_bed(x, y, id == LAKE_ISLAND);
            [bed, (surface - bed).max(0.0), 0.0, 0.0]
        })
    } else {
        let radius = setup.number("disk_radius_m")? / dx;
        let inside = setup.number("disk_depth_m")?;
        let outside = setup.number("outer_depth_m")?;
        grid(setup, [nx, ny], dx, stop, label, |i, j| {
            let x = i as f64 - (nx - 1) as f64 / 2.0;
            let y = j as f64 - (ny - 1) as f64 / 2.0;
            [
                0.0,
                if x * x + y * y < radius * radius {
                    inside
                } else {
                    outside
                },
                0.0,
                0.0,
            ]
        })
    }
}

fn lake_bed(x: f64, y: f64, island: bool) -> f64 {
    let bed = 0.5 * libm::sin(2.0 * PI * x / 64.0) * libm::cos(2.0 * PI * y / 32.0)
        + if x > 40.0 { 0.3 } else { 0.0 };
    if !island {
        return bed;
    }
    if (44.0..50.0).contains(&x) && (10.0..16.0).contains(&y) {
        return 2.5;
    }
    bed + (3.0 * (1.0 - libm::hypot(x - 20.0, y - 40.0) / 12.0)).max(0.0)
}

pub(super) fn column(case: &Case) -> Result<StudyRun, String> {
    let setup = Setup(case.setup.as_ref().ok_or("missing A03 setup")?);
    let nx = setup.count("cells_x")?;
    let ny = setup.count("cells_y")?;
    let dx = setup.number("cell_size_m")?;
    let stage = setup.number("initial_surface_m")?;
    let steps = setup.count("steps")? as u64;
    let n = setup.number("manning_n")?;
    if (nx, ny, steps) != (64, 64, 500)
        || dx != 1.0
        || stage != 4.0
        || n != 0.03
        || setup.number("domain_x_m")? != 64.0
        || setup.number("domain_y_m")? != 64.0
        || setup.number("initial_velocity_m_s")? != 0.0
        || setup.number("dry_depth_threshold_m")? != 1e-6
        || setup.number("cfl")? != 0.9
        || setup.gravity()? != 9.81
        || setup.0.get("boundaries").and_then(toml::Value::as_str) != Some("wall")
        || setup.0.get("scheme_config").and_then(toml::Value::as_str) != Some("order1")
        || setup.0.get("precision").and_then(toml::Value::as_str) != Some("double")
    {
        return Err("A03 setup differs from the frozen water-column configuration".into());
    }
    let mut run = grid(
        &setup,
        [nx, ny],
        dx,
        Stop::Steps(steps),
        "square-64".into(),
        |i, j| {
            let x = (i as f64 + 0.5) * dx;
            let y = (j as f64 + 0.5) * dx;
            let bed = lake_bed(x, y, true);
            let inside = (x - 32.0) * (x - 32.0) + (y - 20.0) * (y - 20.0) < 100.0;
            let depth = if inside { (stage - bed).max(0.0) } else { 0.0 };
            [bed, depth, 0.0, 0.0]
        },
    )?;
    run.study.manning = Some(Manning {
        default: Roughness {
            n,
            source: "validation/cases/a03-conservation-volume/case.toml [setup].manning_n".into(),
        },
        zones: Vec::new(),
        zone_ids: Vec::new(),
    });
    Ok(run)
}

fn vortex(setup: &Setup, n: usize) -> Result<StudyRun, String> {
    let dx = setup.number("side_m")? / n as f64;
    let h = setup.number("depth_m")?;
    let g = setup.number("gravity_m_s2")?;
    let u = setup.number("peak_froude")? * libm::sqrt(g * h);
    let v = u / 2.0;
    let sinc = |x: f64| libm::sin(x) / x;
    let cell_mean = sinc(PI / (2.0 * n as f64)) * sinc(PI / n as f64);
    grid(
        setup,
        [n, n],
        dx,
        Stop::Time(setup.number("final_time_s")?),
        format!("square-{n}"),
        |i, j| {
            let x = PI * (i as f64 + 0.5) / n as f64;
            let y = 2.0 * PI * (j as f64 + 0.5) / n as f64;
            let usin = u * libm::sin(x);
            let vsin = v * libm::sin(y);
            [
                -(usin * usin + vsin * vsin) / (2.0 * g),
                h,
                h * usin * libm::cos(y) * cell_mean,
                -h * vsin * libm::cos(x) * cell_mean,
            ]
        },
    )
}

pub(super) fn wave_reference(
    root: &Path,
    case: &Case,
    index: usize,
    study: &HydraulicStudy,
) -> Result<Vec<[f64; 2]>, String> {
    metrics::reference(root, case, index, study)
}

pub(super) fn final_metrics(
    root: &Path,
    case: &Case,
    studies: &[StudyRun],
    frames: &[Frame],
) -> Result<Vec<MetricValue>, String> {
    if matches!(case.id.as_str(), LAKE_ISLAND | L09) {
        return Ok(Vec::new());
    }
    metrics::evaluate(root, case, studies, frames)
}
