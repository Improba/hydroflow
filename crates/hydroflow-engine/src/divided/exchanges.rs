//! Discharges between the waters that two faces of the same axis carry.
//!
//! One rule gives them all. In a cell whose face `i` holds the share `a_i` of the water and lets
//! `B_i` out, `G_ij = a_i B_j - a_j B_i` goes from `i` to `j`. A discharge between two cells is
//! split where their shares, laid end to end on `[0, 1]`, overlap. The terms of a pair are added
//! before anything reads them, so the water of each face obeys its own continuity equation.

use super::mesh::{Mesh, Seen};

/// What a face reads from its two cells.
#[derive(Clone, Copy, Debug)]
pub(super) struct Link {
    /// Cells before and after, ghosts included.
    pub cells: [u32; 2],
    /// Cells at the same distance behind them, or the cells themselves.
    pub behind: [u32; 2],
    /// Weights of their depths in the depth of the face.
    pub shares: [f64; 2],
    /// Length, m.
    pub length: f64,
}

/// A pair of faces that exchange water, positive from the first to the second.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pair {
    pub faces: [u32; 2],
    /// Faces at the same distance behind them, or the faces themselves.
    pub behind: [u32; 2],
    /// End of its terms, which start where those of the previous pair end.
    pub end: u32,
}

#[derive(Default)]
pub(super) struct Exchanges {
    pub pairs: Vec<Pair>,
    /// Discharging face and its weight, m.
    pub terms: Vec<(u32, f64)>,
    /// Faces of the other axis around the two cells of each face, with their lengths, m, and the
    /// ends of these lists.
    pub across: Vec<(u32, f64)>,
    pub across_ends: Vec<u32>,
}

/// Weight of a discharging face in the exchange from one face to another.
struct Term {
    pair: [usize; 2],
    face: usize,
    weight: f64,
}

/// Terms under construction. Weights are sums of fractions of two times whole lengths: exact.
struct Terms(Vec<Term>);

impl Terms {
    fn add(&mut self, from: usize, to: usize, face: usize, weight: f64) {
        if from != to && weight != 0.0 {
            let (pair, weight) = if from < to {
                ([from, to], weight)
            } else {
                ([to, from], -weight)
            };
            self.0.push(Term { pair, face, weight });
        }
    }
}

impl Exchanges {
    /// Faces beyond those of the mesh.
    pub fn beyond(mesh: &Mesh) -> usize {
        mesh.sides().len() + 4
    }

    /// Beyond the faces come the far face of each ghost, in the order of the sides, then one face
    /// without speed per side of the domain, for the water that crosses it while moving along it.
    pub fn new(mesh: &Mesh) -> Self {
        let faces = mesh.faces();
        let outside = faces.len() + mesh.sides().len();
        let mut terms = Terms(Vec::new());
        for k in 0..mesh.cells().len() {
            for d in 0..2 {
                let list = mesh.around(k, d);
                for (n, i) in list.iter().enumerate() {
                    for j in &list[n + 1..] {
                        let out = |s: &Seen| s.sign * faces[s.face].length as f64;
                        terms.add(i.face, j.face, j.face, i.share * out(j));
                        terms.add(i.face, j.face, i.face, -j.share * out(i));
                    }
                }
            }
        }
        for (f, face) in faces.iter().enumerate() {
            let [a, b] = face.cells;
            if a.max(b) < mesh.cells().len() {
                overlap(mesh, f, &mut terms);
            }
        }
        for (k, side) in mesh.sides().iter().enumerate() {
            let face = &faces[side.face];
            let sign = if side.side % 2 == 1 { 1.0 } else { -1.0 };
            let out = sign * face.length as f64;
            terms.add(side.face, faces.len() + k, side.face, out);
            for seen in mesh.around(side.cell, 1 - face.axis) {
                terms.add(seen.face, outside + side.side, side.face, seen.share * out);
            }
        }
        let mut exchanges = Self::default();
        exchanges.gather(mesh, terms.0);
        for face in faces {
            for cell in face.cells {
                if cell < mesh.cells().len() {
                    let list = mesh.around(cell, 1 - face.axis);
                    let length = |s: &Seen| mesh.length(&faces[s.face]);
                    let weighed = list.iter().map(|s| (s.face as u32, length(s)));
                    exchanges.across.extend(weighed);
                }
            }
            exchanges.across_ends.push(exchanges.across.len() as u32);
        }
        exchanges
    }

    /// Add up the terms of each pair that come from the same face.
    fn gather(&mut self, mesh: &Mesh, mut terms: Vec<Term>) {
        let faces = mesh.faces();
        terms.sort_by_key(|t| (t.pair, t.face));
        for of_pair in terms.chunk_by(|a, b| a.pair == b.pair) {
            let before = self.terms.len();
            for of_face in of_pair.chunk_by(|a, b| a.face == b.face) {
                let weight: f64 = of_face.iter().map(|t| t.weight).sum();
                let face = of_face[0].face;
                if weight != 0.0 {
                    let unit = mesh.length(&faces[face]) / faces[face].length as f64;
                    self.terms.push((face as u32, weight * unit));
                }
            }
            if self.terms.len() > before {
                let [i, j] = of_pair[0].pair;
                let behind = if j < faces.len() {
                    mesh.faces_behind(i, j)
                } else {
                    [i, j]
                };
                self.pairs.push(Pair {
                    faces: [i as u32, j as u32],
                    behind: behind.map(|k| k as u32),
                    end: self.terms.len() as u32,
                });
            }
        }
    }
}

/// Split the discharge of face `f` between the faces along it, of the cells before and after.
fn overlap(mesh: &Mesh, f: usize, terms: &mut Terms) {
    let face = &mesh.faces()[f];
    let [mut from, mut to] = face
        .cells
        .map(|k| mesh.around(k, 1 - face.axis).iter().copied());
    let (mut a, mut b) = (from.next(), to.next());
    while let (Some(i), Some(j)) = (&mut a, &mut b) {
        let part = i.share.min(j.share);
        terms.add(i.face, j.face, f, part * face.length as f64);
        i.share -= part;
        j.share -= part;
        let ends = (i.share == 0.0, j.share == 0.0);
        if ends.0 {
            a = from.next();
        }
        if ends.1 {
            b = to.next();
        }
    }
}
