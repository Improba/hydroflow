//! Uniform wave cost trial. Build directly with rustc --edition 2024 -O -C codegen-units=1.
//! Usage: BINARY PACKET GEOMETRY KIND 0 NEW_OUTPUT_PATH

mod factor;
mod launch;
#[cfg(test)]
mod tests;

use factor::{Factor, Vector, dot};
use launch::{Column, Packet};
use std::array;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Write};

const H: f64 = 1.0 / 16.0;
const DT: f64 = 1.0 / 32.0;
const HALF: f64 = DT / 2.0;
const SAVE: usize = 4;
const LAMBDA: f64 = 1287.0 / 8870.0;

enum Kind {
    Pair(f64),
    Quintic,
}

struct Request {
    packet: Packet,
    periodic: bool,
    kind: Kind,
}

impl Request {
    fn parse(args: &[OsString]) -> Option<(Self, &OsString)> {
        let [packet, geometry, kind, shear, path] = args else {
            return None;
        };
        if shear != "0" || path.is_empty() {
            return None;
        }
        let packet = Packet::parse(packet.to_str()?)?;
        let periodic = match geometry.to_str()? {
            "O" => true,
            "W" => false,
            _ => return None,
        };
        let kind = match kind.to_str()? {
            "cubic" => Kind::Pair(0.0),
            "reduced" => Kind::Pair(LAMBDA),
            "quintic" => Kind::Quintic,
            _ => return None,
        };
        Some((
            Self {
                packet,
                periodic,
                kind,
            },
            path,
        ))
    }
}

struct State<const N: usize> {
    eta: Vec<f64>,
    psi: Vec<Vector<N>>,
    acceleration: Vec<Vector<N>>,
    predictor: Vec<f64>,
}

impl<const N: usize> State<N> {
    fn new(column: &Column<N>, request: &Request) -> Self {
        let n = request.packet.cells(request.periodic);
        let mut eta = vec![0.0; n];
        let mut psi = vec![[0.0; N]; n + 1];
        column.launch(&request.packet, request.periodic, &mut eta, &mut psi);
        Self {
            eta,
            psi,
            acceleration: vec![[0.0; N]; n + 1],
            predictor: vec![0.0; n],
        }
    }

    fn step(&mut self, midpoint: &mut Factor<N>) {
        // Eliminate eta_mid. Solve (M + HALF^2 B^T B) a = B^T (eta - HALF B psi).
        for i in 0..self.eta.len() {
            let change = (self.psi[i + 1][0] - self.psi[i][0]) / H;
            self.predictor[i] = self.eta[i] - HALF * change;
        }
        midpoint.solve(&self.predictor, &mut self.acceleration);
        let flux = |i: usize| self.psi[i][0] + HALF * self.acceleration[i][0];
        for (i, value) in self.eta.iter_mut().enumerate() {
            *value -= DT * (flux(i + 1) - flux(i)) / H;
        }
        for (face, rate) in self.psi.iter_mut().zip(&self.acceleration) {
            *face = array::from_fn(|j| face[j] + DT * rate[j]);
        }
    }

    // One little-endian record: t, all cell eta, all cell q, all bed pressures.
    fn save(
        &mut self,
        step: usize,
        endpoint: &mut Factor<N>,
        integrals: Vector<N>,
        row: &mut [[u8; 8]],
        output: &mut impl Write,
    ) -> io::Result<()> {
        endpoint.solve(&self.eta, &mut self.acceleration);
        let n = self.eta.len();
        row[0] = (step as f64 * DT).to_le_bytes();
        for i in 0..n {
            let eta = self.eta[i];
            let q = (self.psi[i][0] + self.psi[i + 1][0]) / 2.0;
            // P(0) = eta - integral(D a), using the endpoint acceleration.
            let da =
                array::from_fn(|j| (self.acceleration[i + 1][j] - self.acceleration[i][j]) / H);
            let p = eta - dot(integrals, da);
            if !eta.is_finite() || !q.is_finite() || !p.is_finite() {
                return Err(io::Error::other("nonfinite cell output"));
            }
            row[1 + i] = eta.to_le_bytes();
            row[1 + n + i] = q.to_le_bytes();
            row[1 + 2 * n + i] = p.to_le_bytes();
        }
        if !self.psi.iter().flatten().all(|v| v.is_finite()) {
            return Err(io::Error::other("nonfinite face profile"));
        }
        output.write_all(row.as_flattened())
    }
}

// Use a single pair implementation with runtime coefficients for both two-dimensional spaces.
#[inline(never)]
fn run<const N: usize>(request: &Request, column: Column<N>, mut output: File) -> io::Result<()> {
    let periodic = request.periodic;
    let mut state = State::new(&column, request);
    let cells = state.eta.len();
    let steps = (request.packet.end(periodic) / DT) as usize;
    let mut midpoint = Factor::new(cells, periodic, column.k, column.g, HALF * HALF);
    let mut endpoint = Factor::new(cells, periodic, column.k, column.g, 0.0);
    let mut row = vec![[0; 8]; 1 + 3 * cells];
    let mut saves = 0;
    for step in 0..=steps {
        if step > 0 {
            state.step(&mut midpoint);
        }
        if step % SAVE == 0 {
            state.save(step, &mut endpoint, column.integrals, &mut row, &mut output)?;
            saves += 1;
        }
    }
    output.flush()?;
    let bytes = saves * row.as_flattened().len();
    println!(
        concat!(
            "{{\"cells\":{},\"steps\":{},\"saves\":{},\"coefficients\":{},",
            "\"midpoint_solves\":{},\"endpoint_solves\":{},\"factorizations\":2,",
            "\"launch_solves\":0,\"retries\":0,\"iterations\":0,\"estimates\":0,",
            "\"transfers\":0,\"bytes\":{}}}"
        ),
        cells, steps, saves, N, midpoint.solves, endpoint.solves, bytes
    );
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (request, path) = Request::parse(&args).ok_or_else(|| {
        io::Error::other(
            "expected (lower|higher|crossing|original) (O|W) (cubic|quintic|reduced) 0 NEW_OUTPUT_PATH",
        )
    })?;
    let output = File::create_new(path)?;
    match request.kind {
        Kind::Pair(lambda) => run(&request, Column::pair(lambda), output),
        Kind::Quintic => run(&request, Column::quintic(), output),
    }
}
