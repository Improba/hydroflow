//! Runs of faces, and of exchanges, whose places all follow one another.
//!
//! Where cells have one size, the next face reads the next cells with the same weights. A run is
//! then read as slices, without looking up each place. A face beside another size is a run of one.

use std::ops::Range;

use super::mesh::Mesh;

/// Faces from `first`. The places are those of the first face, and move on by one with each face.
pub(super) struct Faces {
    pub first: usize,
    pub count: usize,
    pub axis: usize,
    /// As in [`super::exchanges::Link`].
    pub cells: [usize; 2],
    pub behind: [usize; 2],
    pub shares: [f64; 2],
    pub length: f64,
    /// Faces of the other axis around the two cells, in the list of the mesh.
    pub across: Range<usize>,
}

/// Exchanges from `first`, in the order of [`exchanges`]. Their places move on as those of faces.
pub(super) struct Flows {
    pub first: usize,
    pub count: usize,
    /// As in [`super::exchanges::Pair`].
    pub faces: [usize; 2],
    pub behind: [usize; 2],
    /// Discharging faces, in the list of the mesh.
    pub terms: Range<usize>,
}

/// Whether `places` are those of `start` moved on by `count`.
fn moved<const N: usize>(places: [u32; N], start: [usize; N], count: usize) -> bool {
    places.map(|k| k as usize) == start.map(|k| k + count)
}

/// The same for two parts of a list, with equal weights.
fn same(list: &[(u32, f64)], part: &Range<usize>, start: &Range<usize>, count: usize) -> bool {
    let (part, start) = (&list[part.clone()], &list[start.clone()]);
    part.len() == start.len()
        && (part.iter().zip(start)).all(|(p, s)| p.0 as usize == s.0 as usize + count && p.1 == s.1)
}

/// Every face of the mesh, in order.
pub(super) fn faces(mesh: &Mesh) -> Vec<Faces> {
    let (across, ends) = (&mesh.exchanges.across, &mesh.exchanges.across_ends);
    let mut runs: Vec<Faces> = Vec::new();
    let mut from = 0;
    for (k, (link, end)) in mesh.links.iter().zip(ends).enumerate() {
        let around = from..*end as usize;
        from = around.end;
        let axis = mesh.faces()[k].axis;
        if let Some(run) = runs.last_mut()
            && (run.axis, run.shares, run.length) == (axis, link.shares, link.length)
            && moved(link.cells, run.cells, run.count)
            && moved(link.behind, run.behind, run.count)
            && same(across, &around, &run.across, run.count)
        {
            run.count += 1;
            continue;
        }
        runs.push(Faces {
            first: k,
            count: 1,
            axis,
            cells: link.cells.map(|k| k as usize),
            behind: link.behind.map(|k| k as usize),
            shares: link.shares,
            length: link.length,
            across: around,
        });
    }
    runs
}

/// Every exchange of the mesh, and the place given to each. The exchanges of any one face keep
/// their order, so the sums over them keep their rounding.
pub(super) fn exchanges(mesh: &Mesh, faces: usize) -> (Vec<Flows>, Vec<usize>) {
    let (pairs, terms) = (&mesh.exchanges.pairs, &mesh.exchanges.terms);
    let range = |k: usize| {
        let start = if k == 0 { 0 } else { pairs[k - 1].end };
        start as usize..pairs[k].end as usize
    };
    // Rank of each pair among those of its two faces, then how many of these have their place.
    let mut count = vec![0_u32; faces];
    let mut next = |face: u32| {
        count[face as usize] += 1;
        count[face as usize] - 1
    };
    let ranks: Vec<[u32; 2]> = pairs.iter().map(|p| p.faces.map(&mut next)).collect();
    let mut done = vec![0_u32; faces];
    let (mut runs, mut places, mut placed) = (Vec::new(), vec![usize::MAX; pairs.len()], 0);
    for (start, pair) in pairs.iter().enumerate() {
        if places[start] != usize::MAX {
            continue;
        }
        let mut run = Flows {
            first: placed,
            count: 0,
            faces: pair.faces.map(|k| k as usize),
            behind: pair.behind.map(|k| k as usize),
            terms: range(start),
        };
        let mut found = Some(start);
        while let Some(k) = found {
            places[k] = placed;
            placed += 1;
            run.count += 1;
            for face in pairs[k].faces {
                done[face as usize] += 1;
            }
            let faces = run.faces.map(|face| (face + run.count) as u32);
            found = (pairs.binary_search_by_key(&faces, |p| p.faces).ok())
                .filter(|k| ranks[*k] == faces.map(|face| done[face as usize]))
                .filter(|k| moved(pairs[*k].behind, run.behind, run.count))
                .filter(|k| same(terms, &range(*k), &run.terms, run.count));
        }
        runs.push(run);
    }
    (runs, places)
}
