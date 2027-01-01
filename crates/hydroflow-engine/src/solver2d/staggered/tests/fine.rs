//! Runs on a divided grid. Limits are those of docs/contracts/fine-zones.md.

use hydroflow_model::hydraulic::{Division, mean, parts};

use super::*;
use crate::{
    base::{Grid, Side},
    divided::{Divided, Mesh, Setup},
};

/// Divide a study, adding `ground` of the centre of each fine cell to its bed. Wet cells keep
/// their level.
pub(super) fn divide(
    mut s: HydraulicStudy,
    levels: Vec<u32>,
    ground: impl Fn(Real, Real) -> Real,
) -> HydraulicStudy {
    let [mut bed, mut h, mut qx, mut qy] = [const { Vec::new() }; 4];
    for (k, &level) in levels.iter().enumerate() {
        let [x, y] = parts([s.nx, s.ny], level);
        let first = h.len();
        for f in 0..x * y {
            let at = |cell: usize, fine: usize, parts: usize| {
                (cell as Real + (fine as Real + 0.5) / parts as Real) * s.dx
            };
            let more = ground(at(k % s.nx, f % x, x), at(k / s.nx, f / x, y));
            let bottom = s.bed[k] + if level > 0 { more } else { 0.0 };
            let depth = if s.h[k] > 0.0 && level > 0 {
                (s.bed[k] + s.h[k] - bottom).max(0.0)
            } else {
                s.h[k]
            };
            let share = if s.h[k] > 0.0 { depth / s.h[k] } else { 0.0 };
            bed.push(bottom);
            h.push(depth);
            qx.push(share * s.qx[k]);
            qy.push(share * s.qy[k]);
        }
        s.h[k] = mean(&h[first..]);
        s.qx[k] = mean(&qx[first..]);
        s.qy[k] = mean(&qy[first..]);
    }
    s.division = Some(Division {
        levels,
        bed,
        h,
        qx,
        qy,
    });
    s
}

/// Two levels around the middle of the grid.
pub(super) fn patch(nx: usize, ny: usize) -> Vec<u32> {
    let far = |c: usize| (c % nx).abs_diff(nx / 2).max((c / nx).abs_diff(ny / 2));
    (0..nx * ny)
        .map(|c| match far(c) {
            0..=2 => 2,
            3 => 1,
            _ => 0,
        })
        .collect()
}

pub(super) fn bumps(x: Real, y: Real) -> Real {
    0.05 * (3.0 * x).sin() * (2.0 * y).cos()
}

/// A zone on dry and wet ground, with a discharge, a falling level and a free side.
fn divided_flood() -> HydraulicStudy {
    let s = flood();
    let levels = patch(s.nx, s.ny);
    divide(s, levels, bumps)
}

#[test]
fn a_run_gives_the_bits_of_the_engine_called_directly() {
    let (nx, ny, steps) = (20, 12, 40);
    let mut s = study(nx, ny, 1.0, Stop::Steps(steps));
    for c in 0..nx * ny {
        s.bed[c] = 0.01 * ((c % nx) as Real) + 0.03 * ((c % 7) as Real);
        s.h[c] = 1.0 - s.bed[c];
    }
    let rough = |n: Real| Roughness {
        n,
        source: "Test".into(),
    };
    s.manning = Some(Manning {
        default: rough(0.03),
        zones: vec![],
        zone_ids: vec![0; nx * ny],
    });
    s.boundaries = Some(Boundaries {
        west: discharge(Signal::Constant(0.8)),
        east: level(Signal::Constant(0.9)),
        ..Boundaries::default()
    });
    let s = divide(s, patch(nx, ny), bumps);
    let division = s.division.as_ref().unwrap();

    let grid = Grid { nx, ny, dx: 1.0 };
    let mesh = Mesh::new(grid, &division.levels, [false; 2]).unwrap();
    // Find each cell by its centre. The corner counts in quarters of a cell here.
    let starts = division.starts([nx, ny]);
    let places: Vec<_> = (mesh.cells().iter())
        .map(|cell| {
            let [x, y] =
                [0, 1].map(|d| (cell.corner[d] as Real + 0.5 * cell.size[d] as Real) / 4.0);
            let k = y as usize * nx + x as usize;
            let n = (1 << division.levels[k]) as Real;
            starts[k] + ((y.fract() * n) as usize) * n as usize + (x.fract() * n) as usize
        })
        .collect();
    let pick = |values: &[Real]| places.iter().map(|&k| values[k]).collect::<Vec<_>>();
    let setup = Setup {
        bed: pick(&division.bed),
        manning: vec![0.03; places.len()],
        mesh,
        sides: grid.whole([
            Side::Discharge {
                q: 0.8,
                speed: None,
                rate: 0.0,
            },
            Side::Level {
                eta: 0.9,
                speed: 0.0,
                rate: 0.0,
            },
            Side::Wall,
            Side::Wall,
        ]),
    };
    let mut direct = Divided::new(setup, pick(&division.h), None).unwrap();
    for _ in 0..steps {
        direct.step(Real::MAX).unwrap();
    }
    let end = run(&s, None, None, 1).pop().unwrap();
    let fine = end.fine.unwrap();
    assert_eq!(pick(&fine.h), direct.h());
    assert_eq!(fine.speeds, direct.speeds());
    assert!(fine.speeds.iter().any(|u| u.abs() > 0.1));
}

#[test]
fn water_that_crosses_the_sides_accounts_for_the_volume() {
    let s = divided_flood();
    let states = run(&s, None, Some(2), 1);
    let volume = |state: &Restart| state.h.iter().sum::<Real>() * s.dx * s.dy;
    let start = volume(&states[0]);
    let mut worst: Real = 0.0;
    for state in &states {
        let moved = state.balance.inflow_m3 - state.balance.outflow_m3;
        let gap = volume(state) - start - moved;
        worst = worst.max(gap.abs() / (start + state.balance.inflow_m3));
    }
    println!("largest relative gap: {worst:e}");
    let end = states.last().unwrap();
    assert!(end.balance.inflow_m3 > 1.0 && end.balance.outflow_m3 > 1.0);
    assert!(worst <= 1e-12, "{worst:e}");
}

#[test]
fn restarts_do_not_change_a_bit() {
    let s = divided_flood();
    let whole = run(&s, None, Some(2), 1);
    for from in [0, 1, 40, whole.len() - 2] {
        let saved = &whole[from];
        saved.validate(&s, Some(2)).unwrap();
        assert_eq!(whole[from..], run(&s, Some(saved), Some(2), 1));
    }
    let mut other = whole[40].clone();
    other.fine.as_mut().unwrap().h[0] += 1e-3;
    assert!(other.validate(&s, Some(2)).is_err());
    other.fine = None;
    assert!(other.validate(&s, Some(2)).is_err());
}

#[test]
fn a_lake_stays_at_rest_over_a_fine_ground() {
    let (nx, ny) = (16, 12);
    let mut s = study(nx, ny, 1.0, Stop::Steps(60));
    for c in 0..nx * ny {
        s.bed[c] = 0.02 * ((c % nx) as Real);
        s.h[c] = 1.0 - s.bed[c];
    }
    s.boundaries = Some(Boundaries {
        west: level(Signal::Constant(1.0)),
        ..Boundaries::default()
    });
    // An island of fine cells rises above the water.
    let island = |x: Real, y: Real| 1.5 * (-((x - 8.3).powi(2) + (y - 6.1).powi(2))).exp();
    let s = divide(s, patch(nx, ny), island);
    assert!(s.division.as_ref().unwrap().h.contains(&0.0));
    let states = run(&s, None, None, 1);
    let speeds = states
        .iter()
        .flat_map(|state| &state.fine.as_ref().unwrap().speeds);
    let worst = speeds.fold(0.0, |most: Real, u| most.max(u.abs()));
    println!("largest speed: {worst:e} m/s");
    assert!(worst <= 1e-12, "{worst:e}");
}

#[test]
fn a_discharge_through_a_divided_side_brings_its_exact_volume() {
    let (nx, ny, inflow) = (12, 9, 0.5);
    let mut s = study(nx, ny, 1.0, Stop::Time(5.0));
    s.h.fill(1.0);
    s.boundaries = Some(Boundaries {
        west: discharge(Signal::Constant(inflow)),
        ..Boundaries::default()
    });
    // The west side has whole cells at its ends and both finer sizes between them.
    let levels: Vec<u32> = (0..nx * ny)
        .map(|c| (c % nx).max((c / nx).abs_diff(ny / 2)))
        .map(|far| 2_usize.saturating_sub(far / 2) as u32)
        .collect();
    let side: Vec<_> = levels.iter().step_by(nx).copied().collect();
    assert_eq!(side, [0, 1, 1, 2, 2, 2, 1, 1, 0]);
    let s = divide(s, levels, bumps);
    let states = run(&s, None, None, 1);
    let volume = |state: &Restart| state.h.iter().sum::<Real>() * s.dx * s.dy;
    let end = states.last().unwrap();
    assert_eq!(end.time, 5.0);
    let exact = inflow * ny as Real * end.time;
    for brought in [end.balance.inflow_m3, volume(end) - volume(&states[0])] {
        let gap = (brought / exact - 1.0).abs();
        println!("relative gap to {exact} m3: {gap:e}");
        assert!(gap <= 1e-12, "{gap:e}");
    }
    assert_eq!(end.balance.outflow_m3, 0.0);
}
