//! Short checks of the mesh and of its exchanges. The trials live in `tests/divided.rs`.

use super::{Divided, Kernel, Mesh, Setup, exchanges::Exchanges, runs};
use crate::base::{Grid, Side};

const WALLS: [Side; 4] = [Side::Wall; 4];

fn mesh(nx: usize, ny: usize, levels: &[u32], periodic: bool) -> Result<Mesh, String> {
    Mesh::new(Grid { nx, ny, dx: 1.0 }, levels, [periodic; 2])
}

fn run(
    mesh: Mesh,
    h: Vec<f64>,
    speeds: Option<Vec<f64>>,
    sides: [Side; 4],
) -> Result<Divided, String> {
    let setup = Setup {
        bed: vec![0.0; h.len()],
        manning: vec![0.0; h.len()],
        sides: mesh.grid().whole(sides),
        mesh,
    };
    Divided::new(setup, h, speeds)
}

/// Faces and discharge of each exchange of the state prepared last.
pub(super) fn exchanged(kernel: &Kernel) -> impl Iterator<Item = ([usize; 2], f64)> {
    (kernel.runs.1.iter()).flat_map(|run| {
        (0..run.count).map(|n| (run.faces.map(|face| face + n), kernel.flows[run.first + n]))
    })
}

#[test]
fn neighbours_two_levels_apart_are_refused() {
    assert!(mesh(3, 1, &[0, 2, 1], false).is_err());
    assert!(mesh(1, 3, &[0, 2, 1], false).is_err());
    assert!(mesh(3, 1, &[0, 1, 2], false).is_ok());
    // The ends of a periodic axis are neighbours.
    let levels = [0, 1, 2, 0, 1, 2, 0, 1, 2];
    assert!(mesh(3, 3, &levels, false).is_ok());
    assert!(mesh(3, 3, &levels, true).is_err());
    assert!(mesh(2, 2, &[0; 4], true).is_err());
    assert!(mesh(1, 1, &[1], false).is_err());
}

/// The product of these sizes wraps to 2, the number of levels given.
#[test]
fn absurd_sizes_are_refused() {
    let half = 1 << (usize::BITS - 1);
    assert!(mesh(half + 1, 2, &[0; 2], false).is_err());
    assert!(mesh(2, half + 1, &[0; 2], false).is_err());
    assert!(mesh(3, 3, &[12; 9], false).is_err());
}

#[test]
fn a_large_cell_has_two_faces_towards_two_small_ones() {
    let square = mesh(2, 2, &[0, 1, 0, 0], false).unwrap();
    assert_eq!(square.cells().len(), 7);
    // Four sides with one cell more on two of them, 2 + 1 faces normal to x and as many to y
    // between the starting cells, and four inside the divided one.
    assert_eq!((square.sides().len(), square.faces().len()), (10, 20));
    let area: f64 = square.areas().iter().sum();
    assert_eq!(area, 4.0);
    // A row is divided along itself only.
    let row = mesh(3, 1, &[0, 1, 2], false).unwrap();
    let sizes: Vec<_> = row.cells().iter().map(|c| row.size(c)).collect();
    assert_eq!(
        sizes[..4],
        [[1.0, 1.0], [0.5, 1.0], [0.5, 1.0], [0.25, 1.0]]
    );
    assert_eq!((sizes.len(), row.faces().len()), (7, 8 + 14));
}

/// The case drawn in the review: a large cell, then two small ones to its east.
#[test]
fn exchanges_around_a_large_cell_follow_the_rule() {
    let mesh = mesh(3, 3, &[0, 0, 0, 0, 0, 1, 0, 0, 0], false).unwrap();
    let large = (mesh.cells().iter())
        .position(|c| mesh.centre(c) == [1.5, 1.5])
        .unwrap();
    let [west, low, high] = mesh.around(large, 0) else {
        panic!("one face west and two east");
    };
    let [south, _] = mesh.around(large, 1) else {
        panic!("one face south and one north");
    };
    assert_eq!([west.share, low.share, high.share], [0.5, 0.25, 0.25]);
    let terms = |a: usize, b: usize| -> Vec<(usize, f64)> {
        let wanted = [a.min(b) as u32, a.max(b) as u32];
        let k = (mesh.exchanges.pairs.iter().position(|p| p.faces == wanted)).unwrap();
        let first = if k == 0 {
            0
        } else {
            mesh.exchanges.pairs[k - 1].end
        };
        let range = first as usize..mesh.exchanges.pairs[k].end as usize;
        let sign = if a < b { 1.0 } else { -1.0 };
        (mesh.exchanges.terms[range].iter())
            .map(|(face, weight)| (*face as usize, sign * weight))
            .collect()
    };
    let sorted = |mut list: Vec<(usize, f64)>| {
        list.sort_by_key(|(face, _)| *face);
        list
    };
    // G = a_i B_j - a_j B_i, with lengths 1 in the west and 1/2 in the east.
    let expected = vec![(west.face, 0.25), (low.face, 0.25)];
    assert_eq!(terms(west.face, low.face), sorted(expected));
    // The face between the two small cells, of length 1/2, also gives half of its discharge.
    let small = mesh.faces()[low.face].cells[1];
    let between = mesh.around(small, 1)[1].face;
    let expected = vec![(low.face, -0.125), (high.face, 0.125), (between, 0.25)];
    assert_eq!(terms(low.face, high.face), sorted(expected));
    // Half of the discharge from the south meets the western face, a quarter each eastern one.
    let below = mesh.faces()[south.face].cells[0];
    let [below_west, below_east] = mesh.around(below, 0) else {
        panic!("one face on each side");
    };
    // The same pairs also exchange through the neighbours of these two cells.
    let from_south = |a: usize, b: usize| {
        let terms = terms(a, b);
        let of_south = terms.iter().filter(|(face, _)| *face == south.face);
        of_south.map(|(_, weight)| *weight).sum::<f64>()
    };
    assert_eq!(from_south(below_west.face, west.face), 0.5);
    assert_eq!(from_south(below_east.face, low.face), 0.25);
    assert_eq!(from_south(below_east.face, high.face), 0.25);
}

/// The water of a face changes by what its exchanges bring, and a dry face gives nothing.
#[test]
fn the_water_of_each_face_obeys_its_exchanges() {
    let levels = [0, 1, 1, 1, 2, 1, 0, 1, 0, 0, 0, 1];
    let mut state = 1_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 40) as f64 / (1_u64 << 24) as f64
    };
    for sides in [WALLS, [Side::Free; 4]] {
        let mesh = mesh(3, 4, &levels, false).unwrap();
        let h: Vec<f64> = (mesh.cells().iter())
            .map(|_| (next() - 0.4).max(0.0))
            .collect();
        let speeds = mesh.faces().iter().map(|_| next() - 0.5).collect();
        let mut flow = run(mesh, h, Some(speeds), sides).unwrap();
        let limit = (flow.kernel.prepare(&flow.states[0], &mut flow.duals[0])).unwrap();
        let (q, mesh, dt) = (&flow.duals[0], &flow.kernel.mesh, 0.9 * limit);
        let mut gains = vec![0.0; mesh.cells().len() + mesh.sides().len()];
        let mut kept: Vec<f64> = q.mass.iter().zip(&mesh.duals).map(|(h, a)| h * a).collect();
        kept.resize(mesh.faces().len() + Exchanges::beyond(mesh), 0.0);
        for (link, flux) in mesh.links.iter().zip(&q.flux) {
            gains[link.cells[0] as usize] -= dt * link.length * flux;
            gains[link.cells[1] as usize] += dt * link.length * flux;
        }
        for ([from, to], flow) in exchanged(&flow.kernel) {
            kept[from] -= dt * flow;
            kept[to] += dt * flow;
            let giver = if flow > 0.0 { from } else { to };
            assert!(
                flow.abs() < 1e-15 || q.mass[giver] > 0.0,
                "a dry face gives"
            );
        }
        for (k, link) in mesh.links.iter().enumerate() {
            let depth = |n: usize| {
                let cell = link.cells[n] as usize;
                let inside = cell < mesh.cells().len();
                if inside {
                    flow.states[0].h[cell] + gains[cell] / mesh.areas[cell]
                } else {
                    0.0
                }
            };
            let end = mesh.duals[k] * (link.shares[0] * depth(0) + link.shares[1] * depth(1));
            assert!(
                (end - kept[k]).abs() < 1e-14,
                "face {k}: {end} and {}",
                kept[k]
            );
        }
    }
}

/// A state that overflows is reported and left as it was.
#[test]
fn a_failed_step_leaves_the_state() {
    let h = vec![1e308, 1e308, 1.0];
    let mut flow = run(mesh(3, 1, &[0; 3], false).unwrap(), h.clone(), None, WALLS).unwrap();
    assert!(flow.step(1.0).is_err() && flow.advance(1.0).is_err());
    assert!(flow.step(f64::NAN).is_err() && flow.step(0.0).is_err());
    assert_eq!(flow.h(), h);
}

/// Runs hold every exchange once, and those of any one face in the order of the mesh: another order
/// would round its sum differently.
#[test]
fn runs_keep_the_order_of_the_exchanges_of_each_face() {
    let mesh = mesh(3, 4, &[0, 1, 1, 1, 2, 1, 0, 1, 0, 0, 0, 1], false).unwrap();
    let count = mesh.faces().len() + Exchanges::beyond(&mesh);
    let (list, places) = runs::exchanges(&mesh, count);
    let pairs = &mesh.exchanges.pairs;
    let mut found = vec![[0; 2]; pairs.len()];
    for run in &list {
        for n in 0..run.count {
            found[run.first + n] = run.faces.map(|face| (face + n) as u32);
        }
    }
    assert!(pairs.iter().zip(&places).all(|(p, k)| p.faces == found[*k]));
    let mut sorted = places.clone();
    sorted.sort_unstable();
    assert!(sorted.into_iter().eq(0..pairs.len()));
    for face in 0..count as u32 {
        let of_face = pairs
            .iter()
            .zip(&places)
            .filter(|(p, _)| p.faces.contains(&face));
        assert!(of_face.map(|(_, k)| *k).is_sorted(), "face {face}");
    }
    assert!(list.iter().any(|run| run.count > 1));
}
