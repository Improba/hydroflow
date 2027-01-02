//! Zones where the grid is finer. See docs/contracts/fine-zones.md.

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use super::{FieldName, Grid, MAX_HYDRAULIC_CELLS, Study, StudyPoint, outline};
use crate::{
    contract::{ContractError, Count, Finite, Index, Label, present},
    hydraulic::{Division, HydraulicStudy, mean, parts},
    terrain_import::TerrainProvenance,
};

/// Deepest level that the solver accepts.
const MAX_LEVEL: u32 = 12;
const MAX_OUTLINE_POINTS: usize = 1_000;
/// Distance within which a point lies on the side of the domain, m.
const ON_SIDE: f64 = 1e-6;
/// Most samples of ground, those of the largest terrain import.
pub const MAX_GROUND_SAMPLES: u64 = 8_000_000;

/// Parts of the grid divided into finer cells, for the staggered scheme only.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Refinement {
    /// At least one. The highest level wins where zones overlap.
    #[schemars(length(min = 1))]
    pub zones: Vec<Zone>,
    /// Elevations finer than the grid. Omit to keep the elevation of each starting cell.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "FineGround")]
    pub ground: Option<FineGround>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub id: Label,
    /// Simple polygon, easting then northing. It closes by itself. Every cell that shares area with it is divided.
    #[schemars(length(min = 3, max = MAX_OUTLINE_POINTS))]
    pub outline: Vec<[Finite; 2]>,
    /// Times the cell side is halved.
    #[schemars(schema_with = "level_schema")]
    pub level: u32,
}

fn level_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({"type": "integer", "minimum": 1, "maximum": MAX_LEVEL})
}

/// Elevations on a rectangle of study cells, with several samples along each cell side.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FineGround {
    /// First study row of the rectangle, from the north.
    pub first_row: Index,
    pub first_column: Index,
    /// Extent in study cells.
    pub rows: Count,
    pub columns: Count,
    /// Samples along each side of a study cell.
    pub divisions: Count,
    /// Rows of samples from north to south, each from west to east.
    #[schemars(length(min = 1))]
    pub elevation_m: Vec<Finite>,
    /// Origin of the raster that gave these samples.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "TerrainProvenance")]
    pub provenance: Option<TerrainProvenance>,
}

/// How the zones were fitted to the grid.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RefinementReport {
    pub zones: Vec<ZoneReport>,
    /// Study cells that share area with an outline, counted once where zones overlap.
    pub refined_cells: u64,
    /// Study cells divided, or divided further, so that neighbours differ by one level at most.
    pub transition_cells: u64,
    pub transition_area_m2: f64,
    /// Study cells before any division, and cells computed after it.
    pub starting_cells: u64,
    pub computed_cells: u64,
    pub smallest_cell_m: f64,
    /// Spacing of the finer ground. Omitted when none is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground_sample_m: Option<f64>,
    /// Largest gap between the elevation of a divided study cell and the mean of its finer ground.
    pub largest_ground_gap_m: f64,
    /// Change of the initial volume of water that comes with the finer ground.
    pub initial_volume_change_m3: f64,
    /// Fine cells of a dry study cell whose ground lies below the initial water level of one of
    /// its four neighbours. They start dry, and water may enter them from the first step.
    pub dry_cells_below_level: u64,
    /// Largest depth of that ground below that level.
    pub largest_depth_below_level_m: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ZoneReport {
    pub id: Label,
    pub level: u32,
    /// Cell side that the level asks for.
    pub cell_side_m: f64,
    /// Study cells of the zone divided further than its level asks, by a finer zone or a transition.
    pub finer_cells: u64,
    /// Side of the smallest cell computed in the zone.
    pub smallest_cell_m: f64,
    /// Area inside the outline.
    pub drawn_area_m2: f64,
    /// Area of the study cells that share area with the outline.
    pub refined_area_m2: f64,
    pub refined_cells: u64,
}

fn refuse<T>(why: String) -> Result<T, ContractError> {
    Err(ContractError::new(format!("domain.refinement {why}")))
}

/// Southwest corner of the grid.
pub(super) fn southwest(grid: &Grid) -> Result<[f64; 2], ContractError> {
    let (easting, northing) = grid.storage_axes()?;
    Ok([easting, northing].map(|axis| axis.edge(0).min(axis.edge(axis.cell_count()))))
}

impl Zone {
    /// Outline from the southwest corner, and the cells that it touches.
    fn fit(
        &self,
        origin: [f64; 2],
        count: [usize; 2],
        size: [f64; 2],
    ) -> Result<(f64, Vec<usize>), ContractError> {
        let id = self.id.as_str();
        if !(3..=MAX_OUTLINE_POINTS).contains(&self.outline.len()) {
            return refuse(format!(
                "zone {id:?} needs an outline of 3 to {MAX_OUTLINE_POINTS} points"
            ));
        }
        if !(1..=MAX_LEVEL).contains(&self.level) {
            return refuse(format!("zone {id:?} needs a level from 1 to {MAX_LEVEL}"));
        }
        let mut points = Vec::with_capacity(self.outline.len());
        for (k, point) in self.outline.iter().enumerate() {
            let mut local = [0.0; 2];
            for d in 0..2 {
                let (at, end) = (point[d].get() - origin[d], count[d] as f64 * size[d]);
                if !(-ON_SIDE..=end + ON_SIDE).contains(&at) {
                    return refuse(format!("zone {id:?} has point {k} outside the grid"));
                }
                local[d] = at.clamp(0.0, end);
            }
            points.push(local);
        }
        if outline::crosses_itself(&points) {
            return refuse(format!(
                "zone {id:?} has an outline that crosses, touches or repeats itself. \
                 Do not repeat the first point at the end"
            ));
        }
        let cells = outline::touched(&points, count, size);
        if cells.is_empty() {
            return refuse(format!("zone {id:?} is too small to touch a cell"));
        }
        Ok((outline::area(&points), cells))
    }
}

/// The cells that share a side with cell `k`.
fn beside(k: usize, [nx, ny]: [usize; 2]) -> impl Iterator<Item = usize> {
    let (i, j) = (k % nx, k / nx);
    let cells = [
        (i > 0).then(|| k - 1),
        (i + 1 < nx).then(|| k + 1),
        (j > 0).then(|| k - nx),
        (j + 1 < ny).then(|| k + nx),
    ];
    cells.into_iter().flatten()
}

/// Raise levels until two neighbours differ by one at most.
fn grade(levels: &mut [u32], [nx, ny]: [usize; 2]) {
    let deepest = levels.iter().max().copied().unwrap_or(0);
    for level in (2..=deepest).rev() {
        for k in 0..levels.len() {
            if levels[k] != level {
                continue;
            }
            for next in beside(k, [nx, ny]) {
                levels[next] = levels[next].max(level - 1);
            }
        }
    }
}

impl Refinement {
    /// Divide a study. Its initial water becomes the mean over the fine cells.
    pub(super) fn resolve(
        &self,
        grid: &Grid,
        study: &mut HydraulicStudy,
    ) -> Result<RefinementReport, ContractError> {
        let (count, size) = ([study.nx, study.ny], [study.dx, study.dy]);
        let cells = study.nx * study.ny;
        let cell_area = study.dx * study.dy;
        if self.zones.is_empty() {
            return refuse("needs at least one zone. Omit it to keep the grid whole".into());
        }
        let origin = southwest(grid)?;
        let mut asked = vec![0; cells];
        let mut zones: Vec<ZoneReport> = Vec::new();
        let mut touched_by = Vec::new();
        for zone in &self.zones {
            if zones.iter().any(|other| other.id == zone.id) {
                return refuse(format!("has two zones named {:?}", zone.id.as_str()));
            }
            let (drawn_area_m2, touched) = zone.fit(origin, count, size)?;
            for &k in &touched {
                asked[k] = zone.level.max(asked[k]);
            }
            zones.push(ZoneReport {
                id: zone.id.clone(),
                level: zone.level,
                cell_side_m: study.dx / f64::from(1_u32 << zone.level),
                finer_cells: 0,
                smallest_cell_m: study.dx / f64::from(1_u32 << zone.level),
                drawn_area_m2,
                refined_area_m2: touched.len() as f64 * cell_area,
                refined_cells: touched.len() as u64,
            });
            touched_by.push(touched);
        }
        let mut levels = asked.clone();
        grade(&mut levels, count);
        for (zone, touched) in zones.iter_mut().zip(&touched_by) {
            let finer = touched.iter().filter(|&&k| levels[k] > zone.level);
            zone.finer_cells = finer.count() as u64;
            let deepest = touched.iter().map(|&k| levels[k]).max().unwrap_or(0);
            zone.smallest_cell_m = study.dx / f64::from(1_u32 << deepest);
        }
        let total = |level: &u32| {
            parts(count, *level)
                .map(|n| n as u64)
                .iter()
                .product::<u64>()
        };
        let computed_cells = levels.iter().map(total).sum::<u64>();
        if computed_cells > MAX_HYDRAULIC_CELLS {
            return refuse(format!(
                "gives {computed_cells} cells in total, more than {MAX_HYDRAULIC_CELLS}. \
                 Use a lower level or a smaller zone"
            ));
        }
        if let Some(ground) = &self.ground {
            ground.check(count, &levels)?;
        }
        let transition_cells = levels.iter().zip(&asked).filter(|(l, a)| l > a).count();
        let deepest = levels.iter().max().copied().unwrap_or(0);
        let mut report = RefinementReport {
            zones,
            refined_cells: asked.iter().filter(|level| **level > 0).count() as u64,
            transition_cells: transition_cells as u64,
            transition_area_m2: transition_cells as f64 * cell_area,
            starting_cells: cells as u64,
            computed_cells,
            smallest_cell_m: study.dx / f64::from(1_u32 << deepest),
            ground_sample_m: (self.ground.as_ref())
                .map(|ground| study.dx / f64::from(ground.divisions.get())),
            largest_ground_gap_m: 0.0,
            initial_volume_change_m3: 0.0,
            dry_cells_below_level: 0,
            largest_depth_below_level_m: 0.0,
        };
        study.division = Some(self.fill(levels, study, &mut report));
        Ok(report)
    }

    fn fill(
        &self,
        levels: Vec<u32>,
        study: &mut HydraulicStudy,
        report: &mut RefinementReport,
    ) -> Division {
        let count = [study.nx, study.ny];
        let room = || Vec::with_capacity(report.computed_cells as usize);
        let [mut bed, mut h, mut qx, mut qy] = [room(), room(), room(), room()];
        let mut added = 0.0;
        let water = study.h.clone();
        for (k, &level) in levels.iter().enumerate() {
            let first = bed.len();
            let [x, y] = parts(count, level);
            match &self.ground {
                Some(ground) if level > 0 => {
                    let at = [k % study.nx, study.ny - 1 - k / study.nx];
                    bed.extend((0..x * y).map(|f| ground.mean(at, [x, y], [f % x, f / x])));
                    let gap = (mean(&bed[first..]) - study.bed[k]).abs();
                    report.largest_ground_gap_m = report.largest_ground_gap_m.max(gap);
                }
                _ => bed.resize(first + x * y, study.bed[k]),
            }
            let depth = study.h[k];
            for &ground in &bed[first..] {
                // A wet cell hands on its level. Equal grounds keep the depth to the bit.
                let fine = if depth == 0.0 || ground == study.bed[k] {
                    depth
                } else {
                    (study.bed[k] + depth - ground).max(0.0)
                };
                h.push(fine);
                let wet = depth > study.dry_depth && fine > study.dry_depth;
                let share = if wet { fine / depth } else { 0.0 };
                qx.push(if level > 0 {
                    share * study.qx[k]
                } else {
                    study.qx[k]
                });
                qy.push(if level > 0 {
                    share * study.qy[k]
                } else {
                    study.qy[k]
                });
            }
            if level > 0 && depth == 0.0 {
                let wet = beside(k, count).filter(|&n| water[n] > 0.0);
                let highest = wet.map(|n| study.bed[n] + water[n]).reduce(f64::max);
                for below in bed[first..].iter().filter_map(|b| Some(highest? - b)) {
                    if below > 0.0 {
                        report.dry_cells_below_level += 1;
                        report.largest_depth_below_level_m =
                            report.largest_depth_below_level_m.max(below);
                    }
                }
            }
            if level > 0 {
                study.h[k] = mean(&h[first..]);
                study.qx[k] = mean(&qx[first..]);
                study.qy[k] = mean(&qy[first..]);
                added += study.h[k] - depth;
            }
        }
        report.initial_volume_change_m3 = added * study.dx * study.dy;
        Division {
            levels,
            bed,
            h,
            qx,
            qy,
        }
    }
}

impl FineGround {
    fn check(&self, [nx, ny]: [usize; 2], levels: &[u32]) -> Result<(), ContractError> {
        let [row, column] = [self.first_row, self.first_column].map(|n| n.get() as usize);
        let [rows, columns] = [self.rows, self.columns].map(|n| n.get() as usize);
        if row + rows > ny || column + columns > nx {
            return refuse("ground goes beyond the grid".into());
        }
        let per_cell = u64::from(self.divisions.get()).pow(2);
        let wanted = per_cell.checked_mul((rows * columns) as u64);
        let wanted = match wanted {
            Some(wanted) if wanted <= MAX_GROUND_SAMPLES => wanted,
            _ => return refuse(format!("ground has more than {MAX_GROUND_SAMPLES} samples")),
        };
        if self.elevation_m.len() as u64 != wanted {
            return refuse(format!(
                "ground needs {wanted} elevations, found {}",
                self.elevation_m.len()
            ));
        }
        let covers = |k: usize| {
            (column..column + columns).contains(&(k % nx))
                && (row..row + rows).contains(&(ny - 1 - k / nx))
        };
        if let Some(k) = (0..levels.len()).find(|&k| levels[k] > 0 && !covers(k)) {
            return refuse(format!(
                "ground does not cover the divided cell at row {}, column {}. \
                 Cells added around a zone need it too",
                ny - 1 - k / nx,
                k % nx
            ));
        }
        Ok(())
    }

    /// Mean by area over the fine cell `fine` of a study cell given by column and row from the
    /// north. Fine rows run from south to north.
    fn mean(&self, [column, row]: [usize; 2], parts: [usize; 2], fine: [usize; 2]) -> f64 {
        let n = self.divisions.get() as usize;
        let width = self.columns.get() as usize * n;
        let (left, top) = (
            (column - self.first_column.get() as usize) * n,
            (row - self.first_row.get() as usize) * n,
        );
        // Lengths in parts of a sample, so that they are whole numbers.
        let span = |d: usize| {
            let (from, to) = (fine[d] * n, (fine[d] + 1) * n);
            (from / parts[d]..to.div_ceil(parts[d])).map(move |s| {
                let covered = to.min((s + 1) * parts[d]) - from.max(s * parts[d]);
                (s, covered as f64)
            })
        };
        let (mut sum, mut weight, mut samples) = (0.0, 0.0, 0);
        let mut last = 0.0;
        for (y, across) in span(1) {
            for (x, along) in span(0) {
                last = self.elevation_m[(top + n - 1 - y) * width + left + x].get();
                sum += across * along * last;
                weight += across * along;
                samples += 1;
            }
        }
        if samples == 1 { last } else { sum / weight }
    }
}

impl Study {
    /// Whether a run stores the water level of its divided cells beside the declared fields.
    pub fn stores_divided_level(&self) -> bool {
        let fields = &self.outputs.fields;
        self.domain.refinement.is_some()
            && fields.iter().any(|field| field.name == FieldName::Depth)
    }

    /// Fine cell of each probe in a divided cell, by position in the study. The index is that of
    /// [`Division`]. Empty without zones. Shared edges follow [`GridAxis::cell_at`](super::GridAxis::cell_at).
    pub fn refined_probes(&self, hydraulic: &HydraulicStudy) -> Vec<(usize, usize)> {
        let (Some(division), Ok(axes)) = (&hydraulic.division, self.domain.grid.storage_axes())
        else {
            return Vec::new();
        };
        let count = [hydraulic.nx, hydraulic.ny];
        let starts = division.starts(count);
        let locate = |point: StudyPoint| {
            let (row, column) = self.domain.grid.cell_at(point)?;
            // A hydraulic study counts its rows from the north, the solver from the south.
            let k = (hydraulic.ny - 1 - row as usize) * hydraulic.nx + column as usize;
            let [nx, ny] = parts(count, division.levels[k]);
            let x = axes.0.part_at(column, nx as u32, point.easting_m.get());
            let y = axes.1.part_at(row, ny as u32, point.northing_m.get());
            let fine = (ny - 1 - y as usize) * nx + x as usize;
            (division.levels[k] > 0).then_some(starts[k] + fine)
        };
        (self.domain.probes.iter().enumerate())
            .filter_map(|(k, probe)| Some((k, locate(probe.point)?)))
            .collect()
    }

    /// Cells divided by the zones, as first and last row from the north, then column, all included.
    pub fn divided_extent(&self) -> Result<Option<[u32; 4]>, ContractError> {
        let hydraulic = self.hydraulic_study()?;
        let Some(division) = &hydraulic.division else {
            return Ok(None);
        };
        let (nx, ny) = (hydraulic.nx, hydraulic.ny);
        let divided = (0..nx * ny).filter(|&k| division.levels[k] > 0);
        let extent = divided.fold([u32::MAX, 0, u32::MAX, 0], |[a, b, c, d], k| {
            let (row, column) = ((ny - 1 - k / nx) as u32, (k % nx) as u32);
            [a.min(row), b.max(row), c.min(column), d.max(column)]
        });
        Ok(Some(extent))
    }
}
