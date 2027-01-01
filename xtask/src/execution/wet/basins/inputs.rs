//! Authenticate locked cell averages before decoding in the study interchange order.

use super::{A11, Basin, Case};
use crate::execution::wet::Frame;
use crate::{execution::sha256, fsguard::read_confined};
use hydroflow_model::hydraulic::{HydraulicStudy, Stop};
use std::path::Path;

const DIR: &str = "validation/reports/gates/d1/basins";
const MANIFEST_SHA: &str = "6db55865b0e524e056bca6f0ff825044312f0024fd41802ea3588415333afb98";
const A11_SETUP: &str = include_str!("../../../../../validation/cases/a11-thacker-plan/case.toml");
const L02_SETUP: &str =
    include_str!("../../../../../validation/cases/l02-thacker-dix-periodes/case.toml");

pub(super) fn check_setup(case: &Case, family: &str) -> Result<(), String> {
    let source = if family == A11 { A11_SETUP } else { L02_SETUP };
    let frozen: Case = toml::from_str(source).map_err(|e| format!("frozen basin case: {e}"))?;
    if case.setup != frozen.setup {
        return Err(format!(
            "{} setup differs from registered basin parameters",
            case.id
        ));
    }
    Ok(())
}

pub(super) struct Row {
    pub(super) first: usize,
    pub(super) last: usize,
    pub(super) tv: f64,
    pub(super) center: f64,
}

pub(super) struct Data {
    pub(super) study: HydraulicStudy,
    pub(super) terminal: Frame,
    pub(super) rows: Vec<Row>,
}

impl Data {
    pub(super) fn load(root: &Path, basin: Basin) -> Result<Self, String> {
        let derived = Derived::load(root)?;
        let study = derived.initial(basin)?;
        let (reference_path, digest) = match basin {
            Basin::OnePeriod => (
                "validation/references/analytic/data/thacker_planar.csv",
                "d34ae4fd618496a552924bf2ba8c5de982969c459c528d2883431877a629c167",
            ),
            Basin::Planar => (
                ".work/thacker/thacker_planar_200_10p.csv",
                "8fcc066fe5c4d631e449887de92da6a15e54b88c4eaefe4510fe20dfa9c0e392",
            ),
            Basin::Radial => (
                ".work/thacker/thacker_radial_200_10p.csv",
                "b406171f9b2f0a0a9451e5c657260e3509c52b52f6006070039a81ed377c07da",
            ),
        };
        let terminal = read_verified(root, reference_path, digest)?;
        let terminal = decode_terminal(&terminal, basin)?;
        let rows = if basin == Basin::OnePeriod {
            Vec::new()
        } else {
            decode_rows(&derived.read(DIR, "l02-rows.csv")?, basin)?
        };
        Ok(Self {
            study,
            terminal,
            rows,
        })
    }
}

pub(super) struct Derived<'a> {
    root: &'a Path,
    manifest: String,
}

impl<'a> Derived<'a> {
    pub(super) fn load(root: &'a Path) -> Result<Self, String> {
        let manifest = read_verified(root, &format!("{DIR}/SHA256SUMS"), MANIFEST_SHA)?;
        let manifest = String::from_utf8(manifest).map_err(|e| e.to_string())?;
        Ok(Self { root, manifest })
    }

    fn read(&self, dir: &str, name: &str) -> Result<Vec<u8>, String> {
        let hash = self
            .manifest
            .lines()
            .filter_map(|line| line.split_once("  "))
            .find_map(|(hash, file)| (file == name).then_some(hash))
            .ok_or_else(|| format!("missing derived input digest for {name}"))?;
        read_verified(self.root, &format!("{dir}/{name}"), hash)
    }

    pub(super) fn initial(&self, basin: Basin) -> Result<HydraulicStudy, String> {
        let (dir, name) = match basin {
            Basin::OnePeriod => (DIR, "a11-initial.f64le"),
            Basin::Planar => (".work/thacker", "l02-planar-initial.f64le"),
            Basin::Radial => (".work/thacker", "l02-radial-initial.f64le"),
        };
        decode_initial(&self.read(dir, name)?, basin)
    }
}

fn read_verified(root: &Path, file: &str, expected: &str) -> Result<Vec<u8>, String> {
    let bytes = read_confined(root, file)?;
    if sha256(&bytes) != expected {
        return Err(format!("unexpected SHA-256 for basin input {file}"));
    }
    Ok(bytes)
}

pub(super) fn decode_initial(bytes: &[u8], basin: Basin) -> Result<HydraulicStudy, String> {
    let n = basin.n();
    let cells = n * n;
    if bytes.len() != 4 * cells * 8 {
        return Err("invalid size for basin initial fields".into());
    }
    let field = |k| {
        bytes[k * cells * 8..(k + 1) * cells * 8]
            .chunks_exact(8)
            .map(|w| f64::from_le_bytes(w.try_into().unwrap()))
            .collect()
    };
    let dx = 4.0 / n as f64;
    let study = HydraulicStudy {
        manning: None,
        scheme: None,
        boundaries: None,
        schema_version: 1,
        nx: n,
        ny: n,
        dx,
        dy: dx,
        gravity: 9.81,
        cfl: 0.9,
        dry_depth: 1e-6,
        bed: field(0),
        h: field(1),
        qx: field(2),
        qy: field(3),
        structures: vec![],
        division: None,
        stop: Stop::Time(basin.time(1)),
    };
    study
        .validate()
        .map_err(|e| format!("invalid basin initializer: {e}"))?;
    check_fields(&study, basin)?;
    Ok(study)
}

pub(super) fn check_fields(study: &HydraulicStudy, basin: Basin) -> Result<(), String> {
    // At initialization the planar disk translates with uniform velocity and the
    // radial disk is at rest. Integrate the quadratic on fully submerged cells.
    let radial = basin == Basin::Radial;
    let radius2: f64 = if radial { 0.8 } else { 1.0 };
    let coefficient = 0.1 / radius2.powi(2);
    let center_x = if radial { 2.0 } else { 2.5 };
    let velocity = if radial {
        0.0
    } else {
        0.5 * (2.0_f64 * 9.81 * 0.1).sqrt()
    };
    let dx = study.dx;
    for (i, &depth) in study.h.iter().enumerate() {
        let x = (0.5 + (i % study.nx) as f64) * dx;
        let y = (0.5 + (i / study.nx) as f64) * dx;
        let bed = 0.1 * ((x - 2.0).powi(2) + (y - 2.0).powi(2) - 1.0);
        let xoff = (x - center_x).abs();
        let yoff = (y - 2.0).abs();
        let far2 = (xoff + dx / 2.0).powi(2) + (yoff + dx / 2.0).powi(2);
        let exact = coefficient * (radius2 - xoff.powi(2) - yoff.powi(2) - dx.powi(2) / 6.0);
        if (study.bed[i] - bed).abs() > 2e-15
            || study.qx[i] != 0.0
            || (study.qy[i] - depth * velocity).abs() > 2e-15
            || (far2 < radius2 && (depth - exact).abs() > 1e-12)
        {
            return Err(format!(
                "analytical basin initializer check failed at cell {i}"
            ));
        }
    }
    if basin == Basin::Planar {
        let i = 85 * 200 + 173;
        if [study.h[i], study.qx[i], study.qy[i]]
            .iter()
            .any(|&v| v != 0.0)
        {
            return Err("planar tangent cell must be exactly dry".into());
        }
    }
    Ok(())
}

fn finite(s: &str) -> Result<f64, String> {
    s.parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or_else(|| format!("invalid finite basin value {s}"))
}

pub(super) fn decode_terminal(bytes: &[u8], basin: Basin) -> Result<Frame, String> {
    let n = basin.n();
    let mut frame = Frame {
        h: vec![],
        qx: vec![],
        qy: vec![],
    };
    for line in std::str::from_utf8(bytes)
        .map_err(|e| e.to_string())?
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let mut cols = line.split(',');
        let mut next = || finite(cols.next().ok_or("short basin reference row")?);
        let k = frame.h.len();
        let x = next()?;
        let y = next()?;
        let dx = 4.0 / n as f64;
        if (x - (k % n) as f64 * dx - dx / 2.0).abs() > 1e-14
            || (y - (k / n) as f64 * dx - dx / 2.0).abs() > 1e-14
        {
            return Err(format!("basin reference coordinates disagree at row {k}"));
        }
        frame.h.push(next()?);
        frame.qx.push(next()?);
        frame.qy.push(next()?);
        if cols.next().is_some() {
            return Err("extra basin reference column".into());
        }
    }
    if frame.h.len() != n * n {
        return Err("wrong basin reference row count".into());
    }
    Ok(frame)
}

pub(super) fn decode_rows(bytes: &[u8], basin: Basin) -> Result<Vec<Row>, String> {
    let mut lines = std::str::from_utf8(bytes)
        .map_err(|e| e.to_string())?
        .lines();
    if lines.next() != Some("basin,tick,time_s,first_wet,last_wet,exact_tv,center_depth") {
        return Err("unexpected L02 row reference header".into());
    }
    let mut rows = Vec::new();
    for line in lines {
        let cols = line.split(',').collect::<Vec<_>>();
        if cols.len() != 7 {
            return Err("invalid L02 row record".into());
        }
        if cols[0] != basin.name() {
            continue;
        }
        let tick: u32 = cols[1].parse().map_err(|_| "invalid tick")?;
        let first = cols[3].parse().map_err(|_| "invalid row start")?;
        let last = cols[4].parse().map_err(|_| "invalid row end")?;
        if tick as usize != rows.len()
            || finite(cols[2])? != basin.time(tick)
            || first > last
            || last >= 200
        {
            return Err(format!("invalid L02 row or time at tick {tick}"));
        }
        rows.push(Row {
            first,
            last,
            tv: finite(cols[5])?,
            center: finite(cols[6])?,
        });
    }
    if rows.len() != 101 {
        return Err("missing L02 row reference samples".into());
    }
    Ok(rows)
}
