//! The opening law of OUVERTURES.md, recomputed for established flows: at a
//! fixed point of a pass U satisfies `a = kappa U^2 / 2`, so the discharge of
//! an opening is `c h_L U = c t sqrt(2 a)`.

use crate::scene::G;

/// What one side of an opening offers: depth, level and approach speed towards
/// the opening.
#[derive(Clone, Copy, Debug)]
pub struct Side {
    pub h: f64,
    pub eta: f64,
    pub approach: f64,
}

/// Section of the branch from `from` to `to`: thickness `t` and acceleration
/// `a` after the torrent cap. `None` when the branch is inadmissible.
pub fn section(z: f64, height: f64, c: f64, from: Side, to: Side) -> Option<(f64, f64)> {
    let k = (from.approach * from.approach - to.approach * to.approach) / 2.0;
    let head = (from.eta - z).max(0.0);
    let total = (head + k / G).max(0.0);
    let y = (to.eta - z).max((2.0 / 3.0 * total).min(height));
    let t = y.min(height);
    if !(head > 0.0 && from.h > 0.0 && t > 0.0) {
        return None;
    }
    let mut a = G * (from.eta - z - y) + k;
    let (speed, arriving) = (from.approach, from.h * from.approach);
    if speed * speed > G * from.h && arriving * arriving <= 2.0 * c * c * t * t * a.max(0.0) {
        let kappa = (from.h / t).powi(2);
        a = a.min(kappa * (speed / c).powi(2) / 2.0);
    }
    Some((t, a))
}

/// Established discharge of one opening, positive from `left` to `right`,
/// before the projection `n_a`. `z` is the raised bottom, `height` the useful one.
pub fn discharge(z: f64, height: f64, c: f64, left: Side, right: Side) -> f64 {
    if height <= 0.0 {
        return 0.0;
    }
    let flow = |from, to| match section(z, height, c, from, to) {
        Some((t, a)) if a > 0.0 => c * t * (2.0 * a).sqrt(),
        _ => 0.0,
    };
    let forward = flow(left, right);
    if forward > 0.0 {
        forward
    } else {
        -flow(right, left)
    }
}

/// Free fall without ceiling: the critical discharge of a total head.
pub fn free_fall(total: f64) -> f64 {
    (2.0_f64 / 3.0).powf(1.5) * G.sqrt() * total.max(0.0).powf(1.5)
}

/// Speed after one pass of `lambda = dt / dx`, from `speed`, with the branches
/// of OUVERTURES.md, part 4.
pub fn pass_speed(
    z: f64,
    height: f64,
    c: f64,
    left: Side,
    right: Side,
    speed: f64,
    lambda: f64,
) -> f64 {
    let branch = |from: Side, to, sign: f64| {
        let (t, a) = section(z, height, c, from, to)?;
        let r = speed + sign * lambda * a;
        (sign * r > 0.0).then_some((r, (from.h / t).powi(2)))
    };
    match branch(left, right, 1.0).or_else(|| branch(right, left, -1.0)) {
        Some((r, kappa)) => 2.0 * r / (1.0 + (1.0 + 2.0 * lambda * kappa * r.abs()).sqrt()),
        None => 0.0,
    }
}

/// Speed of the jet of an opening whose water leaves `from`, part 5.
pub fn jet(z: f64, height: f64, c: f64, from: Side, to: Side, speed: f64) -> f64 {
    let Some((mut t, _)) = section(z, height, c, from, to) else {
        return 0.0;
    };
    let k = (from.approach * from.approach - to.approach * to.approach) / 2.0;
    let total = ((from.eta - z).max(0.0) + k / G).max(0.0);
    let mut a = G * (from.eta - z - (to.eta - z).max((2.0 / 3.0 * total).min(height))) + k;
    let arriving = from.h * from.approach;
    let torrent = from.approach * from.approach > G * from.h
        && arriving * arriving <= 2.0 * c * c * t * t * a.max(0.0);
    if torrent {
        let x = ((arriving / c).powi(2) / (2.0 * G * total.powi(3))).min(4.0 / 27.0);
        let angle = 2.0 / 3.0 * (27.0 * x / 4.0).sqrt().asin();
        t = total / 3.0 * (2.0 * (angle / 2.0).sin().powi(2) + 3.0_f64.sqrt() * angle.sin());
        a = G * (from.eta - z - t) + k;
    }
    let w = speed.abs();
    (w * from.h / t).min(w.max((2.0 * a.max(0.0)).sqrt()))
}
