/// Columns before the thresholds.
const MAX_DEPTH: usize = 0;
const MAX_DEPTH_TIME: usize = 1;
const MAX_SPEED: usize = 2;
const MAX_DEPTH_SPEED: usize = 3;
const FIXED: usize = 4;
/// Columns for each threshold: arrival, closed duration and start of the open interval.
const PER_THRESHOLD: usize = 3;

/// Values stored for one cell.
pub const fn columns(thresholds: usize) -> usize {
    FIXED + PER_THRESHOLD * thresholds
}

/// A quantity read back for one cell. Thresholds are given by index.
#[derive(Clone, Copy, Debug)]
pub enum Quantity {
    MaxDepth,
    MaxDepthTime,
    MaxSpeed,
    MaxDepthSpeed,
    Arrival(usize),
    Duration(usize),
}

/// One column after another, each with one value per cell. NaN means absent.
pub struct Block {
    values: Vec<f64>,
    cells: usize,
    /// Whether some interval above a threshold is still open.
    open: bool,
}

/// Square below which a new magnitude cannot reach `peak`. The margin covers
/// rounding. Tiny peaks always need the full comparison.
fn floor(peak: f64) -> f64 {
    let square = peak * peak;
    if square > 1e-280 {
        square * (1.0 - 1e-12)
    } else {
        0.0
    }
}

impl Block {
    pub(super) fn new(cells: usize, thresholds: usize) -> Self {
        let mut values = vec![0.0; cells * columns(thresholds)];
        let (fixed, rest) = values.split_at_mut(cells * FIXED);
        fixed[cells * MAX_DEPTH_TIME..cells * (MAX_DEPTH_TIME + 1)].fill(f64::NAN);
        for threshold in rest.chunks_exact_mut(cells * PER_THRESHOLD) {
            threshold[..cells].fill(f64::NAN);
            threshold[2 * cells..].fill(f64::NAN);
        }
        Self {
            values,
            cells,
            open: false,
        }
    }

    /// The columns in storage order.
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// Rebuild a block from its stored columns.
    pub fn from_values(cells: usize, values: Vec<f64>) -> Self {
        let open = values[cells * FIXED..]
            .chunks_exact(cells * PER_THRESHOLD)
            .any(|threshold| threshold[2 * cells..].iter().any(|since| !since.is_nan()));
        Self {
            values,
            cells,
            open,
        }
    }

    pub(super) fn counting(&self) -> bool {
        self.open
    }

    pub(super) fn observe(&mut self, dry: f64, thresholds: &[f64], time: f64, state: [&[f64]; 3]) {
        let n = self.cells;
        let [h, qx, qy] = state.map(|field| &field[..n]);
        let (fixed, rest) = self.values.split_at_mut(n * FIXED);
        let (depth, fixed) = fixed.split_at_mut(n);
        let (depth_time, fixed) = fixed.split_at_mut(n);
        let (speed, depth_speed) = fixed.split_at_mut(n);
        for i in 0..n {
            if h[i] <= dry {
                continue;
            }
            if h[i] > depth[i] {
                depth[i] = h[i];
                depth_time[i] = time;
            }
            let (u, v) = (qx[i] / h[i], qy[i] / h[i]);
            // Most steps move no peak. Skip the slower exact magnitude for them.
            let square = u * u + v * v;
            let still = u == 0.0 && v == 0.0;
            let below = square < floor(speed[i]) && square * h[i] * h[i] < floor(depth_speed[i]);
            if still || below {
                continue;
            }
            let magnitude = libm::hypot(u, v);
            speed[i] = speed[i].max(magnitude);
            depth_speed[i] = depth_speed[i].max(h[i] * magnitude);
        }

        let mut open = false;
        for (&threshold, columns) in thresholds
            .iter()
            .zip(rest.chunks_exact_mut(n * PER_THRESHOLD))
        {
            let (arrival, columns) = columns.split_at_mut(n);
            let (closed, since) = columns.split_at_mut(n);
            for i in 0..n {
                let above = h[i] > threshold;
                open |= above;
                if above == since[i].is_nan() {
                    if above {
                        since[i] = time;
                        if arrival[i].is_nan() {
                            arrival[i] = time;
                        }
                    } else {
                        closed[i] += time - since[i];
                        since[i] = f64::NAN;
                    }
                }
            }
        }
        self.open = open;
    }

    /// Whether the columns can follow from a history that ends at these depths.
    pub(super) fn agrees(&self, dry: f64, thresholds: &[f64], time: f64, depths: &[f64]) -> bool {
        let n = self.cells;
        let column = |index: usize| &self.values[n * index..n * (index + 1)];
        let instant = |t: f64| (0.0..=time).contains(&t);
        let peaks = depths.iter().enumerate().all(|(i, &h)| {
            let peak = column(MAX_DEPTH)[i];
            let (speed, product) = (column(MAX_SPEED)[i], column(MAX_DEPTH_SPEED)[i]);
            let timed = column(MAX_DEPTH_TIME)[i];
            if peak == 0.0 {
                h <= dry && timed.is_nan() && speed == 0.0 && product == 0.0
            } else {
                peak > dry
                    && (h <= dry || h <= peak)
                    && instant(timed)
                    && speed >= 0.0
                    && product >= 0.0
            }
        });
        peaks
            && thresholds.iter().enumerate().all(|(k, &threshold)| {
                let first = FIXED + PER_THRESHOLD * k;
                let [arrival, closed, since] = [0, 1, 2].map(|offset| column(first + offset));
                depths.iter().enumerate().all(|(i, &h)| {
                    let reached = column(MAX_DEPTH)[i] > threshold;
                    reached != arrival[i].is_nan()
                        && (!reached || instant(arrival[i]))
                        && instant(closed[i])
                        && (h > threshold) != since[i].is_nan()
                        && (since[i].is_nan() || since[i] >= arrival[i] && since[i] <= time)
                })
            })
    }

    /// Whether the last observed depth of a cell was above a threshold.
    pub fn above_at_end(&self, cell: usize, threshold: usize) -> bool {
        let since = FIXED + PER_THRESHOLD * threshold + 2;
        !self.values[self.cells * since + cell].is_nan()
    }

    pub fn value(&self, cell: usize, quantity: Quantity, end: f64) -> Option<f64> {
        let at = |column: usize| self.values[self.cells * column + cell];
        if at(MAX_DEPTH) == 0.0 {
            return None;
        }
        let threshold = |k: usize| FIXED + PER_THRESHOLD * k;
        match quantity {
            Quantity::MaxDepth => Some(at(MAX_DEPTH)),
            Quantity::MaxDepthTime => Some(at(MAX_DEPTH_TIME)),
            Quantity::MaxSpeed => Some(at(MAX_SPEED)),
            Quantity::MaxDepthSpeed => Some(at(MAX_DEPTH_SPEED)),
            Quantity::Arrival(k) => Some(at(threshold(k))).filter(|t| !t.is_nan()),
            Quantity::Duration(k) => {
                let since = at(threshold(k) + 2);
                let open = if since.is_nan() { 0.0 } else { end - since };
                Some(at(threshold(k) + 1) + open)
            }
        }
    }
}
