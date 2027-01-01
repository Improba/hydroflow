//! L07's frozen unsigned LCG32 stream and exact integer input bytes.

use super::{CASE_PATH, Case, StudyRun};
use hydroflow_model::hydraulic::{HydraulicStudy, Manning, Roughness, Stop};

pub(super) const GENERATOR: &str = "lcg32-grid-v1";
// Independently enumerated in validation/reports/gates/r0/reproducibility/results.json.
pub(super) const CORPUS_SHA256: &str =
    "44ba396a8b4cf620345d27b7fda898750779767cf5adcffe47e53c9061e9a52e";
pub(super) const DRAWS: usize = 200;
const SEED: u32 = 20261229;
const NX: usize = 48;
const NY: usize = 48;
const STEPS: u64 = 2000;
const DX: f64 = 0.25;
const GRAVITY: f64 = 9.81;
const CFL: f64 = 0.9;
const DRY_DEPTH: f64 = 1e-6;
const DEPTH_TICK: f64 = 1.0 / 1024.0;
const VELOCITY_TICK: f64 = 1.0 / 256.0;
const MIN_N: u8 = 15;
const MAX_N: u8 = 80;
const N_DENOMINATOR: f64 = 1000.0;

#[derive(Clone, Copy)]
pub(super) struct Config {
    pub(super) seed: u32,
}

impl Config {
    pub(super) fn new(case: &Case) -> Result<Self, String> {
        let setup = case.setup.as_ref().ok_or("missing L07 setup")?;
        let expect = |name, expected: toml::Value| {
            if setup.get(name) == Some(&expected) {
                Ok(())
            } else {
                Err(format!(
                    "L07 setup.{name} differs from the frozen generator"
                ))
            }
        };
        for (name, value) in [
            ("draw_generator", GENERATOR),
            (
                "draw_generator_spec",
                "validation/reports/gates/r0/reproducibility/README.md",
            ),
            ("grid", "square"),
            ("boundaries", "wall"),
            ("scheme_config", "order1"),
            ("precision", "double"),
        ] {
            expect(name, value.into())?;
        }
        for (name, value) in [
            ("random_seed", i64::from(SEED)),
            ("draws", DRAWS as i64),
            ("cells_x", NX as i64),
            ("cells_y", NY as i64),
            ("steps", STEPS as i64),
            ("manning_denominator", N_DENOMINATOR as i64),
        ] {
            expect(name, value.into())?;
        }
        for (name, value) in [
            ("cell_size_m", DX),
            ("gravity_m_s2", GRAVITY),
            ("cfl", CFL),
            ("dry_depth_threshold_m", DRY_DEPTH),
            ("depth_tick_m", DEPTH_TICK),
            ("velocity_tick_m_s", VELOCITY_TICK),
            ("manning_n_min", f64::from(MIN_N) / N_DENOMINATOR),
            ("manning_n_max", f64::from(MAX_N) / N_DENOMINATOR),
        ] {
            expect(name, value.into())?;
        }
        for (name, limits) in [
            ("wet_depth_ticks", [1, 512]),
            ("velocity_ticks", [-512, 511]),
            ("manning_ticks", [i64::from(MIN_N), i64::from(MAX_N)]),
        ] {
            expect(
                name,
                toml::Value::Array(limits.into_iter().map(toml::Value::Integer).collect()),
            )?;
        }
        expect(
            "bed_levels_m",
            toml::Value::Array((0..8).map(|step| (f64::from(step) / 4.0).into()).collect()),
        )?;
        Ok(Self { seed: SEED })
    }

    pub(super) fn generator(self) -> Lcg {
        Lcg(self.seed)
    }

    pub(super) fn study(self, draw: usize, cells: &[Cell]) -> Result<(StudyRun, f64), String> {
        let depth_ticks = check_ticks(cells)?;
        let roughness = |tick| Roughness {
            n: f64::from(tick) / N_DENOMINATOR,
            source: format!("{CASE_PATH} [setup].manning_ticks; {GENERATOR} tick {tick}"),
        };
        let mut study = HydraulicStudy {
            schema_version: 1,
            nx: NX,
            ny: NY,
            dx: DX,
            dy: DX,
            gravity: GRAVITY,
            cfl: CFL,
            dry_depth: DRY_DEPTH,
            structures: vec![],
            division: None,
            stop: Stop::Steps(STEPS),
            bed: Vec::with_capacity(cells.len()),
            h: Vec::with_capacity(cells.len()),
            qx: Vec::with_capacity(cells.len()),
            qy: Vec::with_capacity(cells.len()),
            manning: None,
            scheme: None,
            boundaries: None,
        };
        let mut zone_ids = Vec::with_capacity(cells.len());
        for cell in cells {
            let depth = f64::from(cell.depth) * DEPTH_TICK;
            study.bed.push(f64::from(cell.bed) / 4.0);
            study.h.push(depth);
            study.qx.push(depth * f64::from(cell.u) * VELOCITY_TICK);
            study.qy.push(depth * f64::from(cell.v) * VELOCITY_TICK);
            zone_ids.push(usize::from(cell.manning - MIN_N));
        }
        study.manning = Some(Manning {
            default: roughness(MIN_N),
            zones: (MIN_N + 1..=MAX_N).map(roughness).collect(),
            zone_ids,
        });
        let volume = f64::from(depth_ticks) * DEPTH_TICK * DX * DX;
        Ok((
            StudyRun {
                label: format!("draw-{draw}"),
                study,
            },
            volume,
        ))
    }
}

pub(super) struct Lcg(u32);

impl Lcg {
    fn word(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0
    }

    pub(super) fn draw(&mut self) -> Vec<Cell> {
        (0..NX * NY)
            .map(|index| {
                let bed = (self.word() >> 29) as u8;
                let wet = self.word() >= (1 << 30);
                let depth_word = self.word();
                let depth = if wet {
                    1 + (depth_word >> 23) as u16
                } else {
                    0
                };
                let u = (self.word() >> 22) as i16 - 512;
                let v = (self.word() >> 22) as i16 - 512;
                let range = u64::from(MAX_N - MIN_N + 1);
                let manning = MIN_N + ((range * u64::from(self.word())) >> 32) as u8;
                let (bed, depth, u, v) = match index {
                    0 => (0, 0, 0, 0),
                    1 => (7, 1, 256, -256),
                    2 => (bed, 512, -256, 256),
                    _ if depth == 0 => (bed, 0, 0, 0),
                    _ => (bed, depth, u, v),
                };
                Cell {
                    bed,
                    depth,
                    u,
                    v,
                    manning,
                }
            })
            .collect()
    }
}

pub(super) struct Cell {
    bed: u8,
    depth: u16,
    u: i16,
    v: i16,
    manning: u8,
}

pub(super) fn pack(cells: &[Cell]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(cells.len() * 8);
    for cell in cells {
        bytes.push(cell.bed);
        bytes.extend(cell.depth.to_le_bytes());
        bytes.extend(cell.u.to_le_bytes());
        bytes.extend(cell.v.to_le_bytes());
        bytes.push(cell.manning);
    }
    bytes
}

pub(super) fn check_ticks(cells: &[Cell]) -> Result<u32, String> {
    if cells.len() != NX * NY {
        return Err("wrong number of L07 cells".into());
    }
    let mut volume = 0_u32;
    for (index, cell) in cells.iter().enumerate() {
        if cell.bed > 7
            || cell.depth > 512
            || !(-512..=511).contains(&cell.u)
            || !(-512..=511).contains(&cell.v)
            || !(MIN_N..=MAX_N).contains(&cell.manning)
        {
            return Err(format!("out-of-range L07 ticks at cell {index}"));
        }
        if cell.depth == 0 && (cell.u != 0 || cell.v != 0) {
            return Err(format!("dry L07 input carries velocity at cell {index}"));
        }
        volume += u32::from(cell.depth);
    }
    let ticks = |cell: &Cell| (cell.depth, cell.u, cell.v);
    if cells[0].bed != 0
        || ticks(&cells[0]) != (0, 0, 0)
        || cells[1].bed != 7
        || ticks(&cells[1]) != (1, 256, -256)
        || ticks(&cells[2]) != (512, -256, 256)
    {
        return Err("invalid L07 wet, dry, velocity or bed-step anchors".into());
    }
    Ok(volume)
}

#[cfg(test)]
mod tests;
