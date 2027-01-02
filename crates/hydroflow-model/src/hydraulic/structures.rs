//! Declared structures: steps, weirs, dykes, gates and bridges.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{HydraulicStudy, Scheme, line};
use crate::contract::{ContractError, Finite, Label, present};

/// Largest discharge coefficient of an opening.
const MAX_COEFFICIENT: f64 = 1.5;

/// Height in metres under which an opening is closed. Levels carry the rounding of coordinates
/// and of interpolation, and no survey is that fine.
const SLIT_M: f64 = 1e-4;
/// Sine under which a direction counts as parallel to a line or to a cell side.
const PARALLEL: f64 = 1e-9;

/// A structure along a line of cell sides. Water passes only through its openings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Structure {
    /// Name, unique among the structures of the study.
    pub id: Label,
    /// Points `[x, y]` in metres, in the coordinates of the grid. The structure takes the cell sides whose two cell centres the line separates.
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
    /// Share of the height between bottom and top that the jet fills, in (0, 1], before the ground hides any of it. Required with `top_m` and refused without it.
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
    /// Useful ceiling, infinite without `top_m`. Equal to the bottom where the ground closes the opening.
    pub top: f64,
    pub coefficient: f64,
    /// Unit vector.
    pub direction: [f64; 2],
    /// 1 where the line has its left before the side, -1 where it has it after.
    pub sign: f64,
}

impl Levels {
    fn point(&self, k: usize) -> f64 {
        match self {
            Self::Uniform(value) => *value,
            Self::Along(values) => values[k],
        }
    }

    /// Between both ends of a segment, with their weights.
    fn at(&self, link: &line::Link) -> f64 {
        match self {
            Self::Uniform(value) => *value,
            Self::Along(values) => {
                let (from, to) = (values[link.segment], values[link.segment + 1]);
                // Rounding never leaves the ends, so a constant stays exact.
                let level = link.weights[0] * from + link.weights[1] * to;
                level.clamp(from.min(to), from.max(to))
            }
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
                && (0..points).any(|k| top.point(k) <= bottom.point(k))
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

    /// Given span at a point of the line. Without a bottom it holds all the ground.
    fn span(&self, k: usize) -> [f64; 2] {
        let level = |levels: &Option<Levels>| levels.as_ref().map(|levels| levels.point(k));
        [
            level(&self.bottom_m).unwrap_or(f64::NEG_INFINITY),
            level(&self.top_m).unwrap_or(f64::INFINITY),
        ]
    }

    /// Bottom and useful ceiling on a face, both at the bed where the ground closes it. The
    /// ground can hide a part of the height that the jet fills, never move it.
    fn levels(&self, link: &line::Link, bed: f64) -> [f64; 2] {
        let bottom = self.bottom_m.as_ref().map_or(bed, |levels| levels.at(link));
        let top = match (&self.top_m, self.contraction) {
            (Some(top), Some(contraction)) => {
                let top = top.at(link);
                if contraction == 1.0 {
                    top
                } else {
                    (bottom + contraction * (top - bottom)).min(top)
                }
            }
            _ => f64::INFINITY,
        };
        let bottom = bottom.max(bed);
        [bottom, top.max(bottom)]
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
        for (k, opening) in self.openings.iter().enumerate() {
            for (other, below) in self.openings[..k].iter().enumerate() {
                if let Some(point) = overlap(opening, below, self.line.len()) {
                    return Err(format!(
                        "openings[{other}] and openings[{k}] overlap in height along segment {}",
                        point.saturating_sub(1)
                    ));
                }
            }
        }
        Ok(())
    }

    /// Direction of the jet through a segment that carries a face.
    fn jet(&self, segment: usize, given: Option<[f64; 2]>) -> Result<[f64; 2], String> {
        let [a, b] = [self.line[segment], self.line[segment + 1]];
        let normal =
            unit([b[1] - a[1], a[0] - b[0]]).expect("only real segments cross a cell side");
        let Some([x, y]) = given else {
            return Ok(normal);
        };
        if (x * normal[0] + y * normal[1]).abs() < PARALLEL {
            return Err(format!(
                "direction is parallel to segment {segment} of the line"
            ));
        }
        Ok([x, y])
    }

    /// Faces of the structure, appended to `out`.
    fn resolve(
        &self,
        index: usize,
        study: &HydraulicStudy,
        out: &mut Vec<FaceOpening>,
    ) -> Result<line::Trace, String> {
        self.check()?;
        let given = self.direction.and_then(unit);
        // From the lowest opening up. None overlaps, so their order holds along the line.
        let mut upward: Vec<_> = (0..self.openings.len()).collect();
        upward.sort_by(|&a, &b| {
            let low = |k: usize| self.openings[k].span(0)[0];
            low(a).total_cmp(&low(b))
        });
        let mut open = vec![false; self.openings.len()];
        let mut crossed = open.clone();
        let trace = line::trace(&self.line, [study.nx, study.ny], study.dx)?;
        for link in &trace.faces {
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
                direction: self.jet(link.segment, given)?,
                sign: link.sign,
            };
            if self.openings.is_empty() {
                out.push(face);
            }
            let mut levels = vec![[bed; 2]; self.openings.len()];
            let mut below = bed;
            for &k in &upward {
                let [bottom, top] = self.openings[k].levels(link, bed);
                // Openings in contact can only overlap by rounding, and levels in contact only
                // leave a slit by rounding.
                let bottom = bottom.max(below);
                below = if top - bottom < SLIT_M { bottom } else { top };
                levels[k] = [bottom, below];
            }
            for (k, opening) in self.openings.iter().enumerate() {
                let [bottom, top] = levels[k];
                if top > bottom {
                    open[k] = true;
                    crossed[k] |= face.direction[face.axis].abs() > PARALLEL;
                }
                out.push(FaceOpening {
                    opening: Some(k),
                    bottom,
                    top,
                    coefficient: opening.coefficient,
                    ..face
                });
            }
        }
        if let Some(k) = open.iter().position(|open| !open) {
            return Err(format!(
                "openings[{k}] is below the ground along the whole line, up to the height that its jet fills. Check the terrain and the contraction, or remove the opening"
            ));
        }
        if let Some(k) = crossed.iter().position(|crossed| !crossed) {
            return Err(format!(
                "openings[{k}] lets nothing through: on the grid its jet runs along every open cell side. Check direction or use smaller cells"
            ));
        }
        Ok(trace)
    }
}

/// First point of the line by which two openings have overlapped. Levels are linear in between,
/// so two openings stay apart along a segment when the same one is above at both ends.
fn overlap(a: &StructureOpening, b: &StructureOpening, points: usize) -> Option<usize> {
    let mut order = None;
    (0..points).find(|&k| {
        let ([low, high], [other_low, other_high]) = (a.span(k), b.span(k));
        let above = low >= other_high;
        !above && high > other_low || *order.get_or_insert(above) != above
    })
}

fn unit([x, y]: [f64; 2]) -> Option<[f64; 2]> {
    let length = libm::hypot(x, y);
    (length > 0.0 && length.is_finite()).then(|| [x / length, y / length])
}

impl HydraulicStudy {
    /// Openings and walls of the structures on the cell sides that carry them, by structure,
    /// then in the order of the grid, then by opening. Call only once the other fields have been validated.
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
        let mut traces = Vec::new();
        for (k, structure) in self.structures.iter().enumerate() {
            let fail = |why: String| ContractError::new(format!("{}: {why}", name(k)));
            if !ids.insert(&structure.id) {
                return Err(fail("id must be unique".into()));
            }
            let first = all.len();
            traces.push(structure.resolve(k, self, &mut all).map_err(fail)?);
            for face in &all[first..] {
                let owner = *owners.entry((face.axis, face.cell)).or_insert(k);
                if owner != k {
                    return Err(fail(format!(
                        "line shares a cell side with {} on the grid",
                        name(owner)
                    )));
                }
            }
        }
        let end = [self.nx, self.ny].map(|count| count as f64 * self.dx);
        if let Some(touch) = line::contact(&traces, end) {
            let [first, last] = touch.segments;
            let other = match touch.other {
                None => "a side of the domain".into(),
                Some((line, segment)) if line == touch.line => format!("segment {segment}"),
                Some((line, segment)) => format!("segment {segment} of {}", name(line)),
            };
            return Err(ContractError::new(format!(
                "{}: between its two passes by the same two cell centres, in segments {first} and {last}, the line comes within 1 mm of {other}. The grid would lose what they enclose. Move them apart, simplify the line or use smaller cells",
                name(touch.line)
            )));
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
