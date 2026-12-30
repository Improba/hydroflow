//! Cumulative-discharge transfer and the fixed-patch signed-profile sentinel.

use crate::{DT, DX, Profile};
use std::fmt::Write as _;
use std::io;

pub fn expand([middle, top]: [f64; 2]) -> Profile {
    [0.5 * middle, middle, 0.5 * middle + 0.5 * top, top]
}

pub fn restrict(profile: Profile) -> [f64; 2] {
    [profile[1], profile[3]]
}

pub fn patch_edges(layout: &str) -> Option<[usize; 2]> {
    let positions = match layout {
        "first" => [26.0, 46.0],
        "second" => [30.0, 50.0],
        _ => return None,
    };
    Some(positions.map(|x| (x / DX) as usize))
}

pub fn check_shear(s: Option<f64>) -> io::Result<()> {
    match s {
        Some(0.0) => Ok(()),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "The wave operator requires explicit zero shear",
        )),
    }
}

pub fn p1_element(dz: f64) -> ([[f64; 2]; 2], [[f64; 2]; 2]) {
    let stiffness = 1.0 / dz;
    let mass = dz / 6.0;
    (
        [[stiffness, -stiffness], [-stiffness, stiffness]],
        [[2.0 * mass, mass], [mass, 2.0 * mass]],
    )
}

fn layer_means<const N: usize>(cumulative: [f64; N]) -> [f64; N] {
    let mut previous = 0.0;
    cumulative.map(|value| {
        let mean = (value - previous) * N as f64;
        previous = value;
        mean
    })
}

// At unit depth, m = s/12 and the cumulative integral of s(h - 1/2)
// from the bed to height h is (s/2) h(h - 1).
fn signed_profile(moment: f64) -> Profile {
    [0.25, 0.5, 0.75, 1.0].map(|h| 6.0 * moment * h * (h - 1.0))
}

fn reconstruct(coarse: [f64; 2], moment: f64) -> Profile {
    let base = signed_profile(moment);
    let base_coarse = expand(restrict(base));
    let mut fine = expand(coarse);
    for node in [0, 2] {
        fine[node] += base[node] - base_coarse[node];
    }
    fine
}

#[derive(Clone, Copy)]
enum TransferRecord {
    Signed { coarse: [f64; 2], moment: f64 },
    Magnitude(f64),
}

impl TransferRecord {
    fn to_bytes(self) -> Vec<u8> {
        match self {
            Self::Signed { coarse, moment } => [coarse[0], coarse[1], moment]
                .into_iter()
                .flat_map(f64::to_le_bytes)
                .collect(),
            Self::Magnitude(magnitude) => magnitude.to_le_bytes().to_vec(),
        }
    }

    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        match bytes.as_chunks::<8>() {
            ([magnitude], []) => Some(Self::Magnitude(f64::from_le_bytes(*magnitude))),
            ([middle, top, moment], []) => Some(Self::Signed {
                coarse: [f64::from_le_bytes(*middle), f64::from_le_bytes(*top)],
                moment: f64::from_le_bytes(*moment),
            }),
            _ => None,
        }
    }

    fn reenter(self) -> Option<(f64, [f64; 2], Profile)> {
        match self {
            Self::Signed { coarse, moment } => Some((moment, coarse, reconstruct(coarse, moment))),
            Self::Magnitude(_) => None,
        }
    }
}

fn column_matrix(kappa: f64, surface_shift: f64) -> [[f64; 4]; 4] {
    let mut matrix = [[0.0; 4]; 4];
    let (stiffness, mass) = p1_element(0.25);
    for upper in 1..=4 {
        for (row, left) in stiffness.iter().enumerate() {
            for (col, entry) in left.iter().enumerate() {
                let (i, j) = (upper - 1 + row, upper - 1 + col);
                if i != 0 && j != 0 {
                    matrix[i - 1][j - 1] += entry + kappa * kappa * mass[row][col];
                }
            }
        }
    }
    matrix[3][3] += surface_shift;
    matrix
}

fn column_acceleration(mut matrix: [[f64; 4]; 4], top_force: f64) -> Profile {
    let mut rhs = [0.0, 0.0, 0.0, top_force];
    for pivot in 0..4 {
        for row in pivot + 1..4 {
            let ratio = matrix[row][pivot] / matrix[pivot][pivot];
            for col in pivot + 1..4 {
                matrix[row][col] -= ratio * matrix[pivot][col];
            }
            rhs[row] -= ratio * rhs[pivot];
        }
    }
    for row in (0..4).rev() {
        for col in row + 1..4 {
            rhs[row] -= matrix[row][col] * rhs[col];
        }
        rhs[row] /= matrix[row][row];
    }
    rhs
}

fn zero_shear_mode(reentered: Profile, direction: f64) -> (f64, f64) {
    // At k=1, use elevation cosine and face-discharge sine amplitudes.
    // Reversing the orientation changes the signs of both B and B^T.
    let kappa = direction * 2.0 * (DX / 2.0).sin() / DX;
    let saved_acceleration = column_acceleration(column_matrix(kappa, 0.0), kappa);
    let integral =
        (saved_acceleration[..3].iter().sum::<f64>() + 0.5 * saved_acceleration[3]) / 4.0;
    let eta = 1.0;
    let bed_gain = eta - kappa * integral;

    // Apply the modal midpoint update to a unit elevation over the
    // re-entered profile. Recover the rotation angle from its endpoint.
    let q = reentered[3];
    let predictor = eta - 0.5 * DT * kappa * q;
    let matrix = column_matrix(kappa, (0.5 * DT * kappa).powi(2));
    let acceleration = column_acceleration(matrix, kappa * predictor);
    let q_next = q + DT * acceleration[3];
    let eta_next = eta - DT * kappa * (q + q_next) / 2.0;
    let compliance = saved_acceleration[3] / kappa;
    let omega = (direction * q_next / compliance.sqrt()).atan2(eta_next) / DT;
    (omega, bed_gain)
}

fn json_number(number: Option<f64>) -> String {
    number.map_or_else(|| "null".into(), |value| value.to_string())
}

fn json_array<const N: usize>(values: Option<[f64; N]>) -> String {
    values.map_or_else(|| "null".into(), |array| format!("{array:?}"))
}

pub fn sign_report() -> String {
    let mut json = String::from("[");
    for layout in ["first", "second"] {
        let [west, east] = patch_edges(layout).expect("fixed placement");
        let edges = [(west, "west"), (east, "east")];
        for (direction, [entry, exit]) in [("out", edges), ("back", [edges[1], edges[0]])] {
            let orientation = if entry.0 < exit.0 { 1.0 } else { -1.0 };
            for shear in [Some(-0.5), Some(0.5), None, Some(0.0)] {
                let before = shear.map(|s| signed_profile(s / 12.0));
                let outgoing = match (shear, before) {
                    (Some(s), Some(fine)) => TransferRecord::Signed {
                        coarse: restrict(fine),
                        moment: s / 12.0,
                    },
                    _ => TransferRecord::Magnitude(0.5),
                };
                // Coarsen at the exit and recover the same record on re-entry.
                let bytes = outgoing.to_bytes();
                let incoming =
                    TransferRecord::from_bytes(&bytes).expect("complete transfer record");
                let recovered = incoming.reenter();
                let serialized_moment = recovered.map(|(moment, _, _)| moment);
                let recovered_shear = recovered.map(|(_, _, fine)| {
                    let layers = layer_means(fine);
                    (layers[3] - layers[0]) / 0.75
                });
                let moment = recovered_shear.map(|s| s / 12.0);
                let refused = check_shear(serialized_moment.map(|m| 12.0 * m)).is_err();
                let prediction = recovered
                    .filter(|_| !refused)
                    .map(|(_, _, fine)| zero_shear_mode(fine, orientation));
                for (_, edge) in [exit, entry] {
                    if json.len() > 1 {
                        json.push(',');
                    }
                    write!(
                        json,
                        concat!(
                            "{{\"layout\":\"{}\",\"edge\":\"{}\",\"direction\":\"{}\",\"s\":{},",
                            "\"moment\":{},\"refused\":{},\"omega\":{},\"bed_gain\":{},",
                            "\"before\":{},\"coarse\":{},\"after\":{},\"serialized_moment\":{}}}"
                        ),
                        layout,
                        edge,
                        direction,
                        json_number(shear),
                        json_number(moment),
                        refused,
                        json_number(prediction.map(|(omega, _)| omega)),
                        json_number(prediction.map(|(_, gain)| gain)),
                        json_array(before.map(layer_means)),
                        json_array(recovered.map(|(_, coarse, _)| layer_means(coarse))),
                        json_array(recovered.map(|(_, _, fine)| layer_means(fine))),
                        json_number(serialized_moment)
                    )
                    .expect("format into string");
                }
            }
        }
    }
    json.push(']');
    json
}

#[cfg(test)]
mod tests;
