use crate::columns::Columns;
use crate::output::Output;
use crate::profiles::{check_shear, expand, patch_edges, restrict};
use crate::{DT, DX, Profile};
use std::f64::consts::TAU;
use std::io::{self, Write};
use std::path::Path;

const SAVE_EVERY: usize = 4;
const AMPLITUDE: f64 = 0.001;

pub fn run(geometry: &str, layout: &str, path: &Path, shear: Option<f64>) -> io::Result<()> {
    check_shear(shear)?;
    let (periodic, n, steps) = match geometry {
        "O" => (true, (128.0 / DX) as usize, (116.0 / DT) as usize),
        "W" => (false, (64.0 / DX) as usize, (224.0 / DT) as usize),
        _ => return Err(invalid("unknown wave geometry")),
    };
    let orders = orders(layout, n)?;
    let mut output = Output::new(path, periodic, n)?;
    let mut columns = Columns::new(&orders, periodic);
    let mut eta = vec![0.0; n];
    let mut psi = vec![[0.0; 4]; n + 1];
    let mut mid_eta = vec![0.0; n];
    let mut mid_psi = vec![[0.0; 4]; n + 1];
    let mut acceleration = vec![[0.0; 4]; n + 1];
    let mut q_faces = vec![0.0; n + 1];

    initialize(periodic, &mut eta, &mut q_faces);
    columns.initialize(&q_faces, &mut psi);
    let state_bytes = (eta.capacity() + mid_eta.capacity() + q_faces.capacity()) * size_of::<f64>()
        + (psi.capacity() + mid_psi.capacity() + acceleration.capacity()) * size_of::<Profile>()
        + orders.capacity() * size_of::<usize>();
    drop(q_faces);

    columns.acceleration(&eta, false, &mut acceleration);
    output.endpoint(&eta, &psi, Some(&acceleration))?;

    for step in 1..=steps {
        for (i, predictor) in mid_eta.iter_mut().enumerate() {
            *predictor = eta[i] - (DT / 2.0) * divergence(&psi, i);
        }
        // This solve applies the shared pressure forces to the native face profiles.
        columns.acceleration(&mid_eta, true, &mut acceleration);
        advance_profiles(&orders, &mut psi, &acceleration, &mut mid_psi);

        for (i, midpoint) in mid_eta.iter_mut().enumerate() {
            let next_eta = eta[i] - DT * divergence(&mid_psi, i);
            *midpoint = 0.5 * (eta[i] + next_eta);
            eta[i] = next_eta;
        }
        output.stage(&mid_eta, &mid_psi, &acceleration)?;

        if step % SAVE_EVERY == 0 {
            columns.acceleration(&eta, false, &mut acceleration);
            output.endpoint(&eta, &psi, Some(&acceleration))?;
        } else {
            output.endpoint(&eta, &psi, None)?;
        }
    }

    let output_workspace_bytes = output.bytes();
    output.finish()?;
    summary(
        n,
        steps,
        periodic,
        orders[0],
        columns.bytes(),
        state_bytes,
        output_workspace_bytes,
    )
}

pub(crate) fn orders(layout: &str, n: usize) -> io::Result<Vec<usize>> {
    match layout {
        "two" => Ok(vec![2; n + 1]),
        "four" => Ok(vec![4; n + 1]),
        _ => {
            let [west, east] = patch_edges(layout).ok_or_else(|| invalid("unknown wave layout"))?;
            let mut orders = vec![2; n + 1];
            orders[west + 1..east].fill(4);
            Ok(orders)
        }
    }
}

fn initialize(periodic: bool, eta: &mut [f64], q_faces: &mut [f64]) {
    const PERIOD: f64 = 128.0;
    const CENTER: f64 = 12.0;
    let peak = TAU * 30.0 / PERIOD;
    let modes = std::array::from_fn::<_, 29, _>(|index| {
        let k = TAU * (16 + index) as f64 / PERIOD;
        let weight = (-0.5 * ((k - peak) / 0.22).powi(2)).exp();
        (k, weight)
    });
    let scale = AMPLITUDE / modes.iter().map(|(_, weight)| weight).sum::<f64>();
    for (k, weight) in modes {
        let half_cell = k * DX / 2.0;
        let elevation = scale * weight * half_cell.sin() / half_cell;
        let discharge = elevation * (k * k.tanh()).sqrt() / (k * half_cell.cos());
        let incident = |x: f64| (k * (x - CENTER)).cos();
        for (i, value) in eta.iter_mut().enumerate() {
            let x = (i as f64 + 0.5) * DX;
            let shape = if periodic {
                incident(x)
            } else {
                incident(x) + incident(-x)
            };
            *value += elevation * shape;
        }
        let n = eta.len();
        let start = usize::from(!periodic);
        for (i, value) in q_faces.iter_mut().enumerate().take(n).skip(start) {
            let x = i as f64 * DX;
            let shape = if periodic {
                incident(x)
            } else {
                incident(x) - incident(-x)
            };
            *value += discharge * shape;
        }
    }
    if periodic {
        q_faces[eta.len()] = q_faces[0];
    }
}

fn divergence(psi: &[Profile], cell: usize) -> f64 {
    (psi[cell + 1][3] - psi[cell][3]) / DX
}

fn advance_profiles(
    orders: &[usize],
    psi: &mut [Profile],
    acceleration: &[Profile],
    mid_psi: &mut [Profile],
) {
    for (((order, profile), &rate), midpoint) in
        orders.iter().zip(psi).zip(acceleration).zip(mid_psi)
    {
        let next = if *order == 2 {
            let old = restrict(*profile);
            let change = restrict(rate);
            expand(std::array::from_fn(|node| old[node] + DT * change[node]))
        } else {
            std::array::from_fn(|node| profile[node] + DT * rate[node])
        };
        *midpoint = std::array::from_fn(|node| 0.5 * (profile[node] + next[node]));
        *profile = next;
    }
}

fn summary(
    n: usize,
    steps: usize,
    periodic: bool,
    seam_order: usize,
    column_bytes: usize,
    state_bytes: usize,
    output_workspace_bytes: usize,
) -> io::Result<()> {
    let saved = steps / SAVE_EVERY + 1;
    let physical_solves = 1 + steps + saved;
    let seam_factorizations = if periodic { 3 } else { 0 };
    let seam_solves = if periodic { physical_solves } else { 0 };
    // One chain solve for each seam column in each factor's border.
    let setup_chain_solves = if periodic { 3 * seam_order - 1 } else { 0 };
    let chain_solves = physical_solves + setup_chain_solves;
    let output_bytes =
        ((steps + 1) * (n + 4 * (n + 1)) + steps * (4 * n + 8 * (n + 1)) + 2 * saved)
            * size_of::<f64>();
    let total_workspace_bytes = column_bytes + state_bytes + output_workspace_bytes;
    writeln!(
        io::stdout().lock(),
        concat!(
            "{{\"method\":\"native block LDLT with periodic seam border\",",
            "\"cells\":{},\"steps\":{},\"saved_states\":{},",
            "\"initialization_solves\":1,\"midpoint_solves\":{},\"saved_pressure_solves\":{},",
            "\"chain_factorizations\":3,\"seam_factorizations\":{},",
            "\"chain_solves\":{},\"setup_chain_solves\":{},\"seam_solves\":{},",
            "\"projections\":0,\"retries\":0,\"loss_steps\":0,",
            "\"column_bytes\":{},\"state_and_layout_bytes\":{},\"output_workspace_bytes\":{},",
            "\"total_workspace_bytes\":{},\"output_bytes\":{}}}"
        ),
        n,
        steps,
        saved,
        steps,
        saved,
        seam_factorizations,
        chain_solves,
        setup_chain_solves,
        seam_solves,
        column_bytes,
        state_bytes,
        output_workspace_bytes,
        total_workspace_bytes,
        output_bytes,
    )
}

fn invalid(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, reason)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_edge_faces_are_coarse() {
        let n = 1024;
        let first = orders("first", n).unwrap();
        let second = orders("second", n).unwrap();
        for (orders, west, east) in [(first, 416, 736), (second, 480, 800)] {
            assert_eq!(orders.len(), n + 1);
            for (face, order) in orders.into_iter().enumerate() {
                assert_eq!(order, if west < face && face < east { 4 } else { 2 });
            }
        }
    }

    #[test]
    fn launch_mirrors_discharge_oddly_and_elevation_evenly() {
        let n = 1024;
        let mut period_eta = vec![0.0; 2 * n];
        let mut period_q = vec![0.0; 2 * n + 1];
        let mut wall_eta = vec![0.0; n];
        let mut wall_q = vec![0.0; n + 1];
        initialize(true, &mut period_eta, &mut period_q);
        initialize(false, &mut wall_eta, &mut wall_q);
        assert_eq!(period_q[0], period_q[2 * n]);
        assert_eq!(wall_q[0], 0.0);
        assert_eq!(wall_q[n], 0.0);
        for i in 0..n {
            assert!((wall_eta[i] - period_eta[i] - period_eta[2 * n - 1 - i]).abs() < 1e-16);
        }
        for i in 0..n + 1 {
            assert!((wall_q[i] - period_q[i] + period_q[2 * n - i]).abs() < 1e-16);
        }
        assert!(wall_eta.iter().sum::<f64>().abs() * DX < 1e-16);
    }

    #[test]
    fn face_launch_has_the_prescribed_cell_average() {
        let mut eta = vec![0.0; 2048];
        let mut q = vec![0.0; 2049];
        initialize(true, &mut eta, &mut q);
        let k0 = TAU * 30.0 / 128.0;
        let (integral, total_weight) = (16..=44).fold((0.0, 0.0), |(sum, total_weight), j| {
            let k = TAU * f64::from(j) / 128.0;
            let weight = (-0.5 * ((k - k0) / 0.22).powi(2)).exp();
            let mean_cos = (k * DX).sin() / (k * DX);
            (
                sum + weight * (k.tanh() / k).sqrt() * mean_cos,
                total_weight + weight,
            )
        });
        let measured = (q[192] + q[193]) / 2.0;
        assert!((measured - AMPLITUDE * integral / total_weight).abs() < 1e-16);
    }
}
