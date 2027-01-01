//! Declared structures: steps, weirs, dykes, gates and bridges.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{HydraulicStudy, Scheme, line};
use crate::contract::{ContractError, Finite, Label, present};

/// Largest discharge coefficient of an opening.
const MAX_COEFFICIENT: f64 = 1.5;

/// A structure along a line of cell sides. Water passes only through its openings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Structure {
    /// Name, unique among the structures of the study.
    pub id: Label,
    /// Points `[x, y]` in metres, in the coordinates of the grid. Each one moves to the nearest corner of a cell.
    #[schemars(with = "Vec<[Finite; 2]>", length(min = 2))]
    pub line: Vec<[f64; 2]>,
    /// Direction `[x, y]` of the jet, for instance that of bridge piers. Omit for the perpendicular to each segment.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "[Finite; 2]")]
    pub direction: Option<[f64; 2]>,
    /// Openings one above the other, without overlap. An empty list makes a wall.
    pub openings: Vec<StructureOpening>,
    /// Citation or documented assumption supporting the geometry and the coefficients.
    #[schemars(regex(pattern = r"\S"))]
    pub source: String,
}

/// One opening along the whole line of its structure.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StructureOpening {
    /// Crest or sill elevation in metres. Omit for the ground. Ground above it takes its place.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Levels")]
    pub bottom_m: Option<Levels>,
    /// Elevation in metres of the edge of a gate or deck above the water. Omit without one.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Levels")]
    pub top_m: Option<Levels>,
    /// Share of the height between bottom and top that the jet fills, in (0, 1]. Required with `top_m` and refused without it.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "f64", extend("exclusiveMinimum" = 0, "maximum" = 1))]
    pub contraction: Option<f64>,
    /// Share of free width times discharge coefficient, in (0, 1.5]. One for an ideal opening.
    #[schemars(extend("exclusiveMinimum" = 0, "maximum" = MAX_COEFFICIENT))]
    pub coefficient: f64,
}

/// An elevation in metres, the same along the line or one per point and linear between them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(
    untagged,
    expecting = "an elevation in metres, or a list of one elevation per point of the line"
)]
pub enum Levels {
    Uniform(#[schemars(with = "Finite")] f64),
    Along(#[schemars(with = "Vec<Finite>", length(min = 2))] Vec<f64>),
}

/// An opening, or a wall, on one cell side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceOpening {
    /// Position of the structure in the study.
    pub structure: usize,
    /// Position of the opening in its structure. `None` for a wall.
    pub opening: Option<usize>,
    /// 0 for a side crossed by x, 1 for a side crossed by y.
    pub axis: usize,
    /// `(i, j)`, the cell after the side.
    pub cell: [usize; 2],
    /// Elevation in metres, not below the higher bed of the two cells.
    pub bottom: f64,
    /// Bottom plus the height that the jet fills, infinite without `top_m`. Equal to the bottom where closed.
    pub top: f64,
    pub coefficient: f64,
    /// Unit vector.
    pub direction: [f64; 2],
    /// 1 where the line has its left before the side, -1 where it has it after.
    pub sign: f64,
}

impl Levels {
    fn at(&self, segment: usize, share: f64) -> f64 {
        match self {
            Self::Uniform(value) => *value,
            Self::Along(values) => (1.0 - share) * values[segment] + share * values[segment + 1],
        }
    }

    fn check(&self, name: &str, points: usize) -> Result<(), String> {
        let values = match self {
            Self::Uniform(value) => std::slice::from_ref(value),
            Self::Along(values) if values.len() != points => {
                return Err(format!(
                    "{name} must have one value or one per point of the line, {points} values, found {}",
                    values.len()
                ));
            }
            Self::Along(values) => values,
        };
        if values.iter().any(|value| !value.is_finite()) {
            return Err(format!("{name} must be finite"));
        }
        Ok(())
    }
}

impl StructureOpening {
    fn check(&self, points: usize) -> Result<(), String> {
        if let Some(bottom) = &self.bottom_m {
            bottom.check("bottom_m", points)?;
        }
        if let Some(top) = &self.top_m {
            top.check("top_m", points)?;
            let Some(contraction) = self.contraction else {
                return Err("contraction is required with top_m. Give 1 for a jet that fills the whole height, or about 0.61 under a sharp edge".into());
            };
            if !(contraction > 0.0 && contraction <= 1.0) {
                return Err("contraction must be above 0 and at most 1".into());
            }
            if let Some(bottom) = &self.bottom_m
                && (0..points).any(|k| {
                    let (segment, share) = (k.saturating_sub(1), f64::from(u8::from(k > 0)));
                    top.at(segment, share) <= bottom.at(segment, share)
                })
            {
                return Err("top_m must lie above bottom_m at every point".into());
            }
        } else if self.contraction.is_some() {
            return Err("contraction has a meaning only with top_m".into());
        }
        if !(self.coefficient > 0.0 && self.coefficient <= MAX_COEFFICIENT) {
            return Err(format!(
                "coefficient must be above 0 and at most {MAX_COEFFICIENT}"
            ));
        }
        Ok(())
    }
}

impl Structure {
    fn check(&self) -> Result<(), String> {
        if self.line.len() < 2 {
            return Err("line must have at least two points".into());
        }
        if self.line.iter().flatten().any(|value| !value.is_finite()) {
            return Err("line must be finite".into());
        }
        if self.source.trim().is_empty() {
            return Err("source must cite a source or document an assumption".into());
        }
        if self.direction.is_some_and(|d| unit(d).is_none()) {
            return Err("direction must be finite and not zero".into());
        }
        for (k, opening) in self.openings.iter().enumerate() {
            opening
                .check(self.line.len())
                .map_err(|why| format!("openings[{k}].{why}"))?;
        }
        Ok(())
    }

    /// Jet directions by segment. `None` for a segment without length.
    fn directions(&self) -> Result<Vec<Option<[f64; 2]>>, String> {
        let given = self.direction.and_then(unit);
        let mut directions = Vec::new();
        for (k, ends) in self.line.windows(2).enumerate() {
            let normal = unit([ends[1][1] - ends[0][1], ends[0][0] - ends[1][0]]);
            if let (Some([x, y]), Some([a, b])) = (given, normal)
                && (x * a + y * b).abs() < 1e-9
            {
                return Err(format!("direction is parallel to segment {k} of the line"));
            }
            directions.push(normal.map(|normal| given.unwrap_or(normal)));
        }
        Ok(directions)
    }

    /// Faces of the structure, appended to `out`.
    fn resolve(
        &self,
        index: usize,
        study: &HydraulicStudy,
        out: &mut Vec<FaceOpening>,
    ) -> Result<(), String> {
        self.check()?;
        let directions = self.directions()?;
        let mut open = vec![false; self.openings.len()];
        for link in line::trace(&self.line, [study.nx, study.ny], study.dx)? {
            let [i, j] = link.cell;
            let after = j * study.nx + i;
            let before = after - [1, study.nx][link.axis];
            let bed = study.bed[before].max(study.bed[after]);
            let face = FaceOpening {
                structure: index,
                opening: None,
                axis: link.axis,
                cell: link.cell,
                bottom: bed,
                top: bed,
                coefficient: 1.0,
                direction: directions[link.segment].expect("only real segments cross a cell side"),
                sign: link.sign,
            };
            if self.openings.is_empty() {
                out.push(face);
            }
            let at = |levels: &Levels| levels.at(link.segment, link.share);
            let mut spans: Vec<[f64; 2]> = Vec::new();
            for (k, opening) in self.openings.iter().enumerate() {
                let bottom = opening.bottom_m.as_ref().map_or(bed, at).max(bed);
                let edge = opening.top_m.as_ref().map_or(f64::INFINITY, at).max(bottom);
                for (other, [low, high]) in spans.iter().enumerate() {
                    if bottom.max(*low) < edge.min(*high) {
                        return Err(format!(
                            "openings[{other}] and openings[{k}] overlap in height along segment {}",
                            link.segment
                        ));
                    }
                }
                spans.push([bottom, edge]);
                open[k] |= edge > bottom;
                out.push(FaceOpening {
                    opening: Some(k),
                    bottom,
                    top: match opening.contraction {
                        Some(contraction) => bottom + contraction * (edge - bottom),
                        None => edge,
                    },
                    coefficient: opening.coefficient,
                    ..face
                });
            }
        }
        if let Some(k) = open.iter().position(|open| !open) {
            return Err(format!(
                "openings[{k}].top_m is below the ground along the whole line, so nothing can pass. Check the terrain or remove the opening"
            ));
        }
        Ok(())
    }
}

fn unit([x, y]: [f64; 2]) -> Option<[f64; 2]> {
    let length = x.hypot(y);
    (length > 0.0 && length.is_finite()).then(|| [x / length, y / length])
}

impl HydraulicStudy {
    /// Openings and walls of the structures on the cell sides that carry them, by structure,
    /// then along its line, then by opening. Call only once the other fields have been validated.
    pub fn face_openings(&self) -> Result<Vec<FaceOpening>, ContractError> {
        let mut all: Vec<FaceOpening> = Vec::new();
        if self.structures.is_empty() {
            return Ok(all);
        }
        if !matches!(self.scheme, Some(Scheme::Staggered {})) {
            return Err(ContractError::new(
                "structures need the staggered scheme. Choose it with \"scheme\": {\"kind\": \"staggered\"} or remove the structures",
            ));
        }
        let name = |k: usize| format!("structures[{k}] {:?}", self.structures[k].id.as_str());
        let mut ids = BTreeSet::new();
        let mut owners = BTreeMap::new();
        for (k, structure) in self.structures.iter().enumerate() {
            let fail = |why: String| ContractError::new(format!("{}: {why}", name(k)));
            if !ids.insert(&structure.id) {
                return Err(fail("id must be unique".into()));
            }
            let first = all.len();
            structure.resolve(k, self, &mut all).map_err(fail)?;
            for face in &all[first..] {
                let owner = *owners.entry((face.axis, face.cell)).or_insert(k);
                if owner != k {
                    return Err(fail(format!(
                        "line shares a cell side with {} once moved to the grid nodes",
                        name(owner)
                    )));
                }
            }
        }
        // Each stage of such a pair would create energy, so the engine refuses them.
        let strong: BTreeMap<_, _> = all
            .iter()
            .filter(|face| face.coefficient > 1.0)
            .map(|face| ((face.axis, face.cell), face.structure))
            .collect();
        for (&(axis, mut cell), &k) in &strong {
            cell[axis] += 1;
            if let Some(&other) = strong.get(&(axis, cell)) {
                return Err(ContractError::new(format!(
                    "{} and {}: a single cell separates two openings with a coefficient above 1. Keep two cells between them or lower one coefficient",
                    name(k),
                    name(other)
                )));
            }
        }
        Ok(all)
    }
}
