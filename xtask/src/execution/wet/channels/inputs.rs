//! Cell means and center elevations for the registered steady channels.

use super::{CELLS, Case, MACDONALD, ROWS, SHOCK, SUBCRITICAL, TRANSCRITICAL};
use crate::execution::wet::{StudyRun, cases::Setup};
use crate::{execution::sha256, fsguard::read_confined};
use hydroflow_model::hydraulic::{
    Boundaries, Boundary, HydraulicStudy, Manning, Roughness, Signal, Stop,
};
use std::path::Path;

const BED_FILE: &str = "validation/reports/gates/d1/channel-bed/macdonald-center.f64le";
const BED_SHA: &str = "121f7dc0f1ffb769d2f81350a4bc83b75dc738e0357826937cbc8a01cfba655f";

fn registered(id: &str) -> Result<Case, String> {
    macro_rules! source {
        ($folder:literal) => {
            include_str!(concat!(
                "../../../../../validation/cases/",
                $folder,
                "/case.toml"
            ))
        };
    }
    let text = match id {
        SUBCRITICAL => source!("a07-bosse-fluviale"),
        SHOCK => source!("a07-bosse-ressaut"),
        TRANSCRITICAL => source!("a07-bosse-transcritique"),
        MACDONALD => source!("a08-canal-frottement-ressaut"),
        _ => return Err(format!("unknown registered channel {id}")),
    };
    toml::from_str(text).map_err(|error| error.to_string())
}

pub(super) struct Inputs<'a> {
    pub(super) id: &'a str,
    pub(super) reference: Vec<[f64; 2]>,
    pub(super) inflow: f64,
    dx: f64,
    gravity: f64,
    cfl: f64,
    dry_depth: f64,
    final_time: f64,
    profile: Vec<[f64; 3]>,
    outlet_stage: Option<f64>,
    roughness: Option<f64>,
}

impl<'a> Inputs<'a> {
    pub(super) fn load(root: &Path, case: &'a Case) -> Result<Self, String> {
        let frozen = registered(&case.id)?;
        if frozen.setup != case.setup {
            return Err(format!(
                "{} setup differs from registered parameters",
                case.id
            ));
        }
        let setup = Setup(case.setup.as_ref().ok_or("missing channel setup")?);
        let dx = setup.number("cell_size_m")?;
        let reference = reference(root, case, &frozen, dx)?;
        let macdonald = case.id == MACDONALD;
        let profile = if macdonald {
            let bytes = read_confined(root, BED_FILE)?;
            if bytes.len() != CELLS * 8 || sha256(&bytes) != BED_SHA {
                return Err("unrecognized MacDonald bed input".into());
            }
            bytes
                .chunks_exact(8)
                .zip(&reference)
                .map(|(bytes, &[h, q])| [f64::from_le_bytes(bytes.try_into().unwrap()), h, q])
                .collect()
        } else {
            let stage = setup.number("initial_surface_m")?;
            let wet_limit = if case.id == TRANSCRITICAL {
                setup.number("initial_wet_limit_m")?
            } else {
                setup.number("domain_length_m")?
            };
            (0..CELLS)
                .map(|i| {
                    let s = (i as f64 + 0.5) * dx;
                    let bed = if s > 8.0 && s < 12.0 {
                        0.2 - 0.05 * (s - 10.0).powi(2)
                    } else {
                        0.0
                    };
                    let h = if s <= wet_limit {
                        (stage - bed).max(0.0)
                    } else {
                        0.0
                    };
                    [bed, h, 0.0]
                })
                .collect()
        };
        let outlet_stage = match case.id.as_str() {
            TRANSCRITICAL => None,
            // The analytic outlet bed at s = 100 m is zero.
            MACDONALD => Some(setup.number("outflow_depth_m")?),
            _ => Some(setup.number("outflow_surface_m")?),
        };
        Ok(Self {
            id: &case.id,
            reference,
            inflow: setup.number("inflow_discharge_m2_s")?,
            dx,
            gravity: setup.number("gravity_m_s2")?,
            cfl: setup.number("cfl")?,
            dry_depth: setup.number("dry_depth_threshold_m")?,
            final_time: setup.number("final_time_s")?,
            profile,
            outlet_stage,
            roughness: macdonald.then(|| setup.number("manning_n")).transpose()?,
        })
    }

    pub(super) fn study(&self, along_x: bool) -> StudyRun {
        let inlet = Boundary::Discharge {
            inflow_m2_s: Signal::Constant(self.inflow),
            tangent_m_s: Signal::Constant(0.0),
        };
        let outlet = match self.outlet_stage {
            Some(stage) => Boundary::Level {
                stage_m: Signal::Constant(stage),
                tangent_m_s: Signal::Constant(0.0),
            },
            None => Boundary::Outflow,
        };
        let (nx, ny, axis, boundaries) = if along_x {
            (
                CELLS,
                ROWS,
                "x",
                Boundaries {
                    west: inlet,
                    east: outlet,
                    ..Default::default()
                },
            )
        } else {
            (
                ROWS,
                CELLS,
                "y",
                Boundaries {
                    south: inlet,
                    north: outlet,
                    ..Default::default()
                },
            )
        };
        let field = || Vec::with_capacity(nx * ny);
        let mut study = HydraulicStudy {
            schema_version: 1,
            nx,
            ny,
            dx: self.dx,
            dy: self.dx,
            gravity: self.gravity,
            cfl: self.cfl,
            dry_depth: self.dry_depth,
            structures: vec![],
            division: None,
            stop: Stop::Time(self.final_time),
            scheme: None,
            boundaries: Some(boundaries),
            manning: self.roughness.map(|n| Manning {
                default: Roughness {
                    n,
                    source: "delestre2013swashes, section 3.2.2".into(),
                },
                zones: vec![],
                zone_ids: vec![],
            }),
            bed: field(),
            h: field(),
            qx: field(),
            qy: field(),
        };
        for j in 0..ny {
            for i in 0..nx {
                let [z, h, q] = self.profile[if along_x { i } else { j }];
                study.bed.push(z);
                study.h.push(h);
                study.qx.push(if along_x { q } else { 0.0 });
                study.qy.push(if along_x { 0.0 } else { q });
            }
        }
        StudyRun {
            label: format!("{}-{axis}-{CELLS}", self.id),
            study,
        }
    }
}

fn reference(root: &Path, case: &Case, frozen: &Case, dx: f64) -> Result<Vec<[f64; 2]>, String> {
    let [entry] = case.reference.files.as_slice() else {
        return Err("expected one channel reference".into());
    };
    let expected = &frozen.reference.files[0];
    if expected.path != entry.path || expected.sha256 != entry.sha256 {
        return Err("channel reference differs from registered input".into());
    }
    let path = entry
        .path
        .as_deref()
        .ok_or("missing channel reference path")?;
    let bytes = read_confined(root, path)?;
    if Some(sha256(&bytes)) != expected.sha256 {
        return Err(format!("reference digest mismatch for {path}"));
    }
    let mut profile = Vec::new();
    for line in std::str::from_utf8(&bytes)
        .map_err(|e| e.to_string())?
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let mut cells = line.split(',');
        let mut number = || {
            cells
                .next()
                .and_then(|v| v.parse::<f64>().ok())
                .filter(|v| v.is_finite())
                .ok_or_else(|| format!("invalid channel reference in {path}"))
        };
        let center = number()?;
        let values = [number()?, number()?];
        if center != (profile.len() as f64 + 0.5) * dx || cells.next().is_some() {
            return Err(format!(
                "invalid channel reference grid or columns in {path}"
            ));
        }
        profile.push(values);
    }
    if profile.len() != CELLS {
        return Err(format!("expected {CELLS} channel means in {path}"));
    }
    Ok(profile)
}
