//! How a river shares its discharge between the faces of a side. The share reads what the study
//! declares and the ground, never the water present: `docs/science/models/staggered.md`.

use super::{Side, frame::G};

/// Ground beside one face through which a river enters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inlet {
    /// Bed of the cell inside, m.
    pub bed: f64,
    /// Manning coefficient of that cell, s m^(-1/3). It serves with a slope only.
    pub manning: f64,
    /// Length of the face, m.
    pub length: f64,
}

/// Discharge that a side imposes on a face during a step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Entering {
    /// Mean over the step, m2/s.
    pub q: f64,
    /// Largest that this step or a shorter one can ask for. Condition (C3) reads it.
    pub most: f64,
    pub speed: Option<f64>,
}

impl Entering {
    pub fn new(q: f64, speed: Option<f64>) -> Self {
        Self { q, most: q, speed }
    }

    /// Speed of the entering water, towards the inside, beside a cell of this depth.
    pub fn speed_into(&self, depth: f64) -> f64 {
        // `min` drops the undefined 0 / 0 of a zero discharge into a dry cell.
        self.speed
            .unwrap_or_else(|| (self.q / depth).min(libm::cbrt(G * self.q)))
    }

    /// Largest speed of the entering water.
    pub fn limit(&self) -> f64 {
        self.speed.map_or_else(|| libm::cbrt(G * self.q), f64::abs)
    }

    /// What condition (C3) counts on the face.
    pub fn rate(&self) -> f64 {
        (2.0 * libm::cbrt(G * self.most)).max(self.speed.unwrap_or(0.0).abs())
    }
}

/// Discharge per metre on each face, m2/s. All faces see one water level `L`, each carries what it
/// can below it, `c(d)` for a depth `d = L - bed`, and `L` is the level that carries `discharge`:
/// `sqrt(slope) d^(5/3) / n` with the slope of the river before the side, `sqrt(g) d^(3/2)` without.
pub fn share(inlets: &[Inlet], slope: Option<f64>, discharge: f64) -> Result<Vec<f64>, String> {
    let valid = |inlet: &Inlet| {
        let rough = slope.is_none() || inlet.manning > 0.0;
        inlet.bed.is_finite() && inlet.length > 0.0 && inlet.length.is_finite() && rough
    };
    if inlets.is_empty() || !inlets.iter().all(valid) {
        return Err("a river needs faces, and a Manning coefficient beside its slope".into());
    }
    if slope.is_some_and(|slope| !(slope > 0.0 && slope.is_finite())) {
        return Err("the slope of a river must be positive".into());
    }
    if !(discharge >= 0.0 && discharge.is_finite()) {
        return Err("the discharge of a river must be finite and not negative".into());
    }
    if discharge == 0.0 {
        return Ok(vec![0.0; inlets.len()]);
    }
    let law = Law { slope };
    // Sums in an order of their own give a mirrored river the same bits.
    let mut order: Vec<usize> = (0..inlets.len()).collect();
    let key = |k: usize| [inlets[k].bed, inlets[k].manning, inlets[k].length];
    order.sort_by(|a, b| {
        let pairs = key(*a).into_iter().zip(key(*b));
        pairs.fold(std::cmp::Ordering::Equal, |order, (a, b)| {
            order.then(a.total_cmp(&b))
        })
    });
    let lowest = inlets[order[0]].bed;
    let faces: Vec<_> = (order.iter().map(|k| &inlets[*k]))
        .map(|at| (at.bed - lowest, law.factor(at.manning), at.length))
        .collect();
    // The level that one face alone would need carries too much. The sum is convex, so Newton's
    // method comes down from there to the root without passing it.
    let alone =
        |(bed, factor, length): &(f64, f64, f64)| bed + law.depth(discharge / (length * factor));
    let mut level = faces.iter().map(alone).fold(f64::INFINITY, f64::min);
    for _ in 0..200 {
        let (mut total, mut slope) = (0.0, 0.0);
        for (bed, factor, length) in faces.iter().filter(|face| face.0 < level) {
            let [carried, growth] = law.carried(level - bed);
            total += length * factor * carried;
            slope += length * factor * growth;
        }
        let next = level - (total - discharge) / slope;
        if !(next < level && next > 0.0) {
            break;
        }
        level = next;
    }
    // Depths relative to the level keep a tiny discharge from vanishing.
    let weight = |(bed, factor, _): &(f64, f64, f64)| {
        if *bed < level {
            factor * law.carried((level - bed) / level)[0]
        } else {
            0.0
        }
    };
    let total: f64 = faces.iter().map(|face| face.2 * weight(face)).sum();
    let mut shares = vec![0.0; inlets.len()];
    for (k, face) in order.iter().zip(&faces) {
        shares[*k] = discharge * (weight(face) / total);
    }
    if !shares.iter().all(|q| q.is_finite()) {
        return Err("the discharge of a river cannot be shared".into());
    }
    Ok(shares)
}

/// What a face carries below the common level.
struct Law {
    slope: Option<f64>,
}

impl Law {
    /// Part that does not depend on the depth.
    fn factor(&self, manning: f64) -> f64 {
        self.slope.map_or(G.sqrt(), |slope| slope.sqrt() / manning)
    }

    /// Power of the depth, and its derivative.
    fn carried(&self, depth: f64) -> [f64; 2] {
        let (root, power) = if self.slope.is_some() {
            let root = libm::cbrt(depth);
            (root * root, 5.0 / 3.0)
        } else {
            (depth.sqrt(), 1.5)
        };
        [depth * root, power * root]
    }

    /// Depth of this power.
    fn depth(&self, carried: f64) -> f64 {
        if self.slope.is_some() {
            libm::pow(carried, 0.6)
        } else {
            let root = libm::cbrt(carried);
            root * root
        }
    }
}

/// A river and the faces that it enters by.
pub(crate) struct River {
    inlets: Vec<Inlet>,
    /// Place of each face among those of the sides.
    faces: Vec<usize>,
    slope: Option<f64>,
    discharge: f64,
    rate: f64,
}

impl River {
    /// Rivers of the faces of the sides, given in order with the ground beside them.
    pub fn all<'a>(faces: impl Iterator<Item = (&'a Side, Inlet)>) -> Result<Vec<Self>, String> {
        let mut known: Vec<(u32, Self)> = Vec::new();
        for (k, (side, inlet)) in faces.enumerate() {
            let Side::River {
                river,
                slope,
                discharge,
                rate,
            } = *side
            else {
                continue;
            };
            let place = known.iter().position(|(other, _)| *other == river);
            let place = place.unwrap_or_else(|| {
                let (inlets, faces) = (Vec::new(), Vec::new());
                known.push((
                    river,
                    Self {
                        inlets,
                        faces,
                        slope,
                        discharge,
                        rate,
                    },
                ));
                known.len() - 1
            });
            known[place].1.inlets.push(inlet);
            known[place].1.faces.push(k);
        }
        let rivers: Vec<_> = known.into_iter().map(|(_, river)| river).collect();
        // Any discharge shows whether the ground is valid.
        for river in &rivers {
            share(&river.inlets, river.slope, river.discharge)?;
        }
        Ok(rivers)
    }

    /// Take the values of its first face. Every face of a river has the same.
    pub fn replace<'a>(&mut self, mut side: impl FnMut(usize) -> &'a Side) {
        if let Side::River {
            discharge, rate, ..
        } = *side(self.faces[0])
        {
            (self.discharge, self.rate) = (discharge, rate);
        }
    }

    pub fn varies(&self) -> bool {
        self.rate != 0.0
    }

    /// Give each face its discharge over a step of `dt`. The mean of a discharge that varies in a
    /// straight line is that of the middle. No share shrinks when the discharge grows, so the
    /// larger of the start and of the mean covers every shorter step.
    pub fn enter(&self, dt: f64, mut set: impl FnMut(usize, Entering)) -> Result<(), String> {
        let mean = if self.varies() {
            (self.discharge + 0.5 * dt * self.rate).max(0.0)
        } else {
            self.discharge
        };
        let shares = share(&self.inlets, self.slope, mean)?;
        let most = if mean < self.discharge {
            share(&self.inlets, self.slope, self.discharge)?
        } else {
            shares.clone()
        };
        for ((face, q), most) in self.faces.iter().zip(shares).zip(most) {
            set(
                *face,
                Entering {
                    q,
                    most,
                    speed: None,
                },
            );
        }
        Ok(())
    }
}
