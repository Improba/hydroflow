//! One bounded summary per resolved study component. Raster values never enter a plan.
use std::collections::{BTreeMap, BTreeSet};

use hydroflow_model::{
    contract::Finite,
    coordinates::VerticalDatum,
    study::{Numerics, Study, Terrain},
};
use serde::Serialize;
use serde_json::{Value, json};

use super::fingerprint;
use crate::Result;

pub(super) type Components = BTreeMap<&'static str, Value>;

pub(super) fn changed(before: &Components, after: &Components) -> BTreeSet<&'static str> {
    before
        .keys()
        .chain(after.keys())
        .copied()
        .filter(|key| before.get(key) != after.get(key))
        .collect()
}

fn collection<T: Serialize>(values: &[T]) -> Result<Value> {
    Ok(json!({"count": values.len(), "sha256": fingerprint(values)?}))
}

fn field(values: &[Finite]) -> Result<Value> {
    let mut result = collection(values)?;
    result["min"] = json!(values.iter().map(|value| value.get()).reduce(f64::min));
    result["max"] = json!(values.iter().map(|value| value.get()).reduce(f64::max));
    Ok(result)
}

// Only bounded, non-raster metadata can include a literal value. Keep the
// fingerprint when a large set of segments, zones or long citations is omitted.
fn described<T: Serialize>(values: &[T], budget: usize) -> Result<Value> {
    let mut result = collection(values)?;
    if values.len() <= 16 && serde_json::to_vec(values)?.len() <= budget {
        result["details"] = serde_json::to_value(values)?;
    }
    Ok(result)
}

pub(super) fn summarize(study: &Study) -> Result<Components> {
    let domain = &study.domain;
    let conditions = &study.conditions;
    let vertical = match domain.vertical_datum {
        VerticalDatum::Unknown => json!({"kind": "unknown"}),
        VerticalDatum::Epsg(code) => json!({"kind": "epsg", "epsg": code}),
    };
    let terrain = match &domain.terrain {
        Terrain::SyntheticFlat { .. } => json!(domain.terrain),
        Terrain::Grid { elevation_m } => {
            json!({"kind": "grid", "elevation_m": field(elevation_m)?})
        }
    };
    let mut summary = Components::from([
        ("name", json!(study.name)),
        ("model", json!(study.model)),
        (
            "domain.projected_crs",
            json!({"epsg": domain.projected_crs.epsg}),
        ),
        ("domain.vertical_datum", vertical),
        ("domain.grid", json!(domain.grid)),
        ("domain.terrain", terrain),
        ("domain.probes", collection(&domain.probes)?),
        ("domain.sections", collection(&domain.sections)?),
        (
            "conditions.start_time_utc",
            json!(conditions.start_time_utc),
        ),
        ("conditions.duration_s", json!(conditions.duration_s)),
        (
            "conditions.boundaries",
            described(&conditions.boundaries, 2048)?,
        ),
        ("outputs.every_steps", json!(study.outputs.every_steps)),
        ("outputs.fields", described(&study.outputs.fields, 1024)?),
    ]);
    if !domain.structures.is_empty() {
        summary.insert("domain.structures", described(&domain.structures, 2048)?);
    }
    if let Some(refinement) = &domain.refinement {
        summary.insert(
            "domain.refinement.zones",
            described(&refinement.zones, 2048)?,
        );
        if let Some(ground) = &refinement.ground {
            let mut placed = field(&ground.elevation_m)?;
            placed["first_row"] = json!(ground.first_row);
            placed["first_column"] = json!(ground.first_column);
            placed["rows"] = json!(ground.rows);
            placed["columns"] = json!(ground.columns);
            placed["divisions"] = json!(ground.divisions);
            placed["provenance_sha256"] = json!(fingerprint(&ground.provenance)?);
            summary.insert("domain.refinement.ground", placed);
        }
    }
    if let Some(metadata) = &domain.terrain_metadata {
        summary.insert("domain.terrain_metadata.bed", json!(metadata.bed));
        summary.insert(
            "domain.terrain_metadata.provenance",
            collection(&metadata.provenance)?,
        );
        summary.insert(
            "domain.terrain_metadata.artefact_sha256",
            json!(metadata.artefact_sha256),
        );
    }
    if let Some(mask) = &domain.exclusion_mask {
        summary.insert(
            "domain.exclusion_mask",
            json!({
                "count": mask.excluded.len(),
                "excluded_cells": mask.excluded.iter().filter(|&&value| value).count(),
                "sha256": fingerprint(mask)?,
                "registration": mask.registration,
            }),
        );
    }
    if let Some(initial) = &conditions.initial {
        summary.insert("conditions.initial.depth_m", field(&initial.depth_m)?);
        summary.insert("conditions.initial.qx_m2_s", field(&initial.qx_m2_s)?);
        summary.insert("conditions.initial.qy_m2_s", field(&initial.qy_m2_s)?);
    }
    if let Some(hazard) = &study.outputs.hazard {
        summary.insert("outputs.hazard", json!(hazard));
    }
    match &study.numerics {
        Numerics::Dummy {
            time_step_s,
            warning,
        } => {
            summary.insert("numerics.time_step_s", json!(time_step_s));
            summary.insert("numerics.warning", json!(warning));
        }
        Numerics::Hydraulic {
            gravity,
            cfl,
            dry_depth,
            threads,
            max_runtime_ms,
            manning,
            scheme,
        } => {
            summary.insert("numerics.gravity", json!(gravity));
            summary.insert("numerics.cfl", json!(cfl));
            summary.insert("numerics.dry_depth", json!(dry_depth));
            summary.insert("numerics.threads", json!(threads));
            summary.insert("numerics.max_runtime_ms", json!(max_runtime_ms));
            if let Some(scheme) = scheme {
                summary.insert("numerics.scheme", json!(scheme));
            }
            if let Some(manning) = manning {
                let source = &manning.default.source;
                let citation = if source.len() <= 256 {
                    json!(source)
                } else {
                    json!({"bytes": source.len(), "sha256": fingerprint(source)?})
                };
                summary.insert("numerics.manning.default.n", json!(manning.default.n));
                summary.insert("numerics.manning.default.source", citation);
                summary.insert("numerics.manning.zones", described(&manning.zones, 1024)?);
                summary.insert("numerics.manning.zone_ids", collection(&manning.zone_ids)?);
            }
        }
    }
    Ok(summary)
}
