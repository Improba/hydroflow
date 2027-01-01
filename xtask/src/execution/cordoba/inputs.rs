//! Check the workbook adapter output against M01 and the R0 audit before launching any window.

use super::{Case, Cli, DX, GRAVITY, HydraulicStudy, INTERVAL_S, METRIC, NX, NY, Threshold};
use crate::{execution::sha256, fsguard::read_confined};
use hydroflow_model::hydraulic::{Boundaries, Boundary, Manning, Roughness, Signal, Stop};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

const CASE: &str = "validation/cases/m01-ressauts-obstacle/case.toml";
const AUDIT: &str = "validation/reports/gates/r0/cordoba-score/results.json";
const GENERATOR: &str = "scripts/cordoba.py";
const CASE_DIGEST: &str = "83d0d7e5f63b7b1dbdaa805ffecf8505abb3eda1b5420fcf22f206b6c26006ea";
// Concatenate workbook columns M,N as little-endian binary64 pairs in experiment and row order.
const STATIONS: &str = "cce1d1067196efb37f90297a03de8340ddfb575afdcbce11dec2951307e65d6b";
const FLOWS: [f64; 8] = [
    0.0741, 0.0764, 0.0765, 0.0767, 0.0746, 0.07428, 0.05394, 0.015,
];
const DRY: f64 = 1e-6;

#[derive(Clone, Serialize)]
pub(super) struct Provenance {
    case_sha256: &'static str,
    workbook_sha256: String,
    station_pairs_sha256: String,
    generator_sha256: String,
    generated_inputs_sha256: String,
    cli_sha256: String,
    observed_profile_audit: &'static str,
    attribution: &'static str,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Inputs {
    workbook_sha256: String,
    experiments: [Experiment; 8],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Experiment {
    pub(super) id: usize,
    pub(super) x_in: f64,
    pub(super) q: f64,
    pub(super) outlet_stage: f64,
    pub(super) bed: Vec<f64>,
    pub(super) depth: Vec<f64>,
    pub(super) stations: [Station; 21],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Station {
    pub(super) row: usize,
    pub(super) x: f64,
    pub(super) stage: f64,
}

#[derive(Deserialize)]
struct Audit {
    workbook: String,
    experiments: [Reference; 8],
}

#[derive(Deserialize)]
struct Reference {
    run: usize,
    outlet_row: usize,
    outlet_stage_m: f64,
    inlet_x_m: f64,
    minimum_start_depth_m: f64,
}

pub(super) fn registered<'a>(root: &Path, case: &'a Case) -> Result<&'a Threshold, String> {
    let source = read_confined(root, CASE)?;
    if sha256(&source) != CASE_DIGEST {
        return Err("unrecognized M01 registration".into());
    }
    let frozen =
        crate::model::parse_case(std::str::from_utf8(&source).map_err(|e| e.to_string())?)?;
    let [metric] = case.metric.as_slice() else {
        return Err("expected one M01 metric".into());
    };
    let [threshold] = metric.threshold.as_slice() else {
        return Err("expected one M01 threshold".into());
    };
    if case.id != frozen.id
        || case.setup != frozen.setup
        || metric.name != METRIC
        || metric.observable.as_deref() != Some("upstream-stage-deviation")
        || metric.target.is_some()
        || metric.kind != "scalar"
        || metric.unit != "m"
        || threshold.config != "order1"
        || threshold.kind != "max"
        || threshold.value != frozen.metric[0].threshold[0].value
    {
        return Err("unexpected M01 setup, metric or threshold".into());
    }
    Ok(threshold)
}

pub(super) fn load(root: &Path, cli: &Cli) -> Result<([Experiment; 8], Provenance), String> {
    let generator = read_confined(root, GENERATOR)?;
    if generator != include_bytes!("../../../../scripts/cordoba.py").as_slice() {
        return Err("M01 input generator differs from the verifier build".into());
    }
    let audit: Audit = serde_json::from_slice(&read_confined(root, AUDIT)?)
        .map_err(|e| format!("invalid R0 audit: {e}"))?;
    let result = Command::new("python3")
        .current_dir(root)
        .args(["-I", "-B", GENERATOR])
        .output()
        .map_err(|e| format!("launch M01 generator: {e}"))?;
    if !result.status.success() {
        let diagnostic = String::from_utf8_lossy(&result.stderr);
        return Err(format!(
            "M01 generator {}: {}",
            result.status,
            diagnostic.trim().chars().take(500).collect::<String>()
        ));
    }
    let inputs: Inputs = serde_json::from_slice(&result.stdout)
        .map_err(|e| format!("invalid M01 input JSON: {e}"))?;
    if inputs.workbook_sha256 != audit.workbook {
        return Err("M01 workbook differs from R0 audit".into());
    }
    let mut pairs = Vec::new();
    for (index, experiment) in inputs.experiments.iter().enumerate() {
        experiment.check(index, &audit.experiments[index])?;
        for station in &experiment.stations {
            pairs.extend(station.x.to_le_bytes());
            pairs.extend(station.stage.to_le_bytes());
        }
    }
    let station_pairs_sha256 = sha256(&pairs);
    if station_pairs_sha256 != STATIONS {
        return Err("M01 upstream station pairs disagree with the registered workbook".into());
    }
    let provenance = Provenance {
        case_sha256: CASE_DIGEST,
        workbook_sha256: inputs.workbook_sha256,
        station_pairs_sha256,
        generator_sha256: sha256(&generator),
        generated_inputs_sha256: sha256(&result.stdout),
        cli_sha256: cli.sha256.clone(),
        observed_profile_audit: "validation/reports/gates/r0/steady-profiles/results.md",
        attribution: "Francisco Nicolás Cantero-Chinchilla and Óscar Castro-Orgaz, ROLLER v.2, DOI 10.5281/zenodo.10581318, CC BY 4.0",
    };
    Ok((inputs.experiments, provenance))
}

impl Experiment {
    pub(super) fn center(&self, column: usize) -> f64 {
        self.x_in + (column as f64 + 0.5) * DX
    }

    pub(super) fn outlet_row(&self) -> usize {
        match self.id {
            1 => 178,
            8 => 174,
            _ => 179,
        }
    }

    fn check(&self, index: usize, audit: &Reference) -> Result<(), String> {
        if self.id != index + 1
            || self.id != audit.run
            || self.outlet_row() != audit.outlet_row
            || self.q != FLOWS[index] / 0.405
            || !(0.0 < self.x_in && self.x_in < DX / 2.0)
            || self.x_in != audit.inlet_x_m
            || self.outlet_stage != audit.outlet_stage_m
            || self.bed.len() != NX
            || self.depth.len() != NX
            || self.bed.iter().any(|z| !z.is_finite())
            || self.depth.iter().any(|d| !d.is_finite() || *d <= DRY)
            || self.depth.iter().copied().fold(f64::INFINITY, f64::min)
                != audit.minimum_start_depth_m
        {
            return Err(format!(
                "unrecognized M01 inputs for experiment {}",
                index + 1
            ));
        }
        self.check_stations()?;
        let study = self.study();
        study
            .validate()
            .map_err(|e| format!("invalid M01 study: {e}"))?;
        self.check_faces(&study.h, &study.qx)
    }

    pub(super) fn check_stations(&self) -> Result<(), String> {
        for (index, station) in self.stations.iter().enumerate() {
            if station.row != index + 4
                || station.row >= self.outlet_row()
                || !station.stage.is_finite()
                || !(self.center(0)..=self.center(NX - 1)).contains(&station.x)
                || station.x >= 5.624
                || (index > 0 && station.x <= self.stations[index - 1].x)
            {
                return Err(format!("invalid M01 observation at row {}", station.row));
            }
        }
        if self.maximum_secant() >= 10.0 {
            return Err("M01 observed slope outside the registered range".into());
        }
        Ok(())
    }

    pub(super) fn maximum_secant(&self) -> f64 {
        self.stations
            .windows(2)
            .map(|pair| {
                let slope = (pair[1].stage - pair[0].stage).abs() / (pair[1].x - pair[0].x);
                libm::atan(slope).to_degrees()
            })
            .fold(0.0, f64::max)
    }

    // The CLI enforces admissibility before every update. Also check each endpoint
    // including the very last one, which never becomes another update's input.
    pub(super) fn check_faces(&self, h: &[f64], qx: &[f64]) -> Result<(), String> {
        let critical = libm::cbrt(self.q * self.q / GRAVITY);
        let stage_depth = self.outlet_stage - self.bed[NX - 1];
        let stage_c = (GRAVITY * stage_depth).sqrt();
        for row in 0..NY {
            for (i, sign) in [(row * NX, -1.0), ((row + 1) * NX - 1, 1.0)] {
                let c = (GRAVITY * h[i]).sqrt();
                let normal = sign * qx[i] / h[i];
                let j = normal + 2.0 * c;
                let compatible = if sign < 0.0 {
                    j > (GRAVITY * critical).sqrt()
                } else {
                    stage_depth > DRY && stage_c < j && j < 3.0 * stage_c
                };
                if !(h[i] > DRY && normal.abs() < c && compatible) {
                    return Err(format!("M01 subcritical condition violated at cell {i}"));
                }
            }
        }
        Ok(())
    }

    pub(super) fn study(&self) -> HydraulicStudy {
        HydraulicStudy {
            schema_version: 1,
            nx: NX,
            ny: NY,
            dx: DX,
            dy: DX,
            gravity: GRAVITY,
            cfl: 0.9,
            dry_depth: DRY,
            bed: self.bed.repeat(NY),
            h: self.depth.repeat(NY),
            qx: vec![self.q; NX * NY],
            qy: vec![0.0; NX * NY],
            manning: Some(Manning {
                default: Roughness {
                    n: 0.01,
                    source: "M01 registered flume roughness, case.toml setup.manning_n".into(),
                },
                zones: vec![],
                zone_ids: vec![],
            }),
            scheme: None,
            structures: vec![],
            division: None,
            boundaries: Some(Boundaries {
                west: Boundary::Discharge {
                    inflow_m2_s: Signal::Constant(self.q),
                    tangent_m_s: Signal::Constant(0.0),
                },
                east: Boundary::Level {
                    stage_m: Signal::Constant(self.outlet_stage),
                    tangent_m_s: Signal::Constant(0.0),
                },
                ..Boundaries::default()
            }),
            stop: Stop::Time(f64::from(INTERVAL_S)),
        }
    }
}
