use super::{check_shear, expand, restrict, sign_report};
use crate::Profile;
#[test]
fn coarse_round_trip_is_exact_and_preserves_top() {
    for coarse in [[0.375, -0.75], [-0.75, 0.375], [0.0, 0.0]] {
        assert_eq!(restrict(expand(coarse)), coarse);
        assert_eq!(expand(coarse)[3], coarse[1]);
    }
}

fn layers(profile: Profile) -> Profile {
    let [a, b, c, d] = profile;
    [4.0 * a, 4.0 * (b - a), 4.0 * (c - b), 4.0 * (d - c)]
}

#[test]
fn velocity_projection_loses_only_unresolved_kinetic_energy() {
    for fine in [[0.125, -0.25, 0.875, 1.25], [-0.125, 0.25, -0.875, -1.25]] {
        let coarse = expand(restrict(fine));
        assert_eq!(coarse[3], fine[3]);
        assert_eq!(expand(restrict(coarse)), coarse);
        let before = layers(fine);
        let after = layers(coarse);
        let residual = std::array::from_fn(|i| before[i] - after[i]);
        let energy = |u: Profile| u.into_iter().map(|v| v * v).sum::<f64>() / 8.0;
        assert_eq!(energy(before) - energy(after), energy(residual));
        assert_eq!(energy(residual), 0.8125);
    }
}

#[test]
fn signed_input_policy() {
    for shear in [
        None,
        Some(-0.5),
        Some(0.5),
        Some(f64::NAN),
        Some(f64::INFINITY),
    ] {
        assert!(check_shear(shear).is_err());
    }
    assert!(check_shear(Some(0.0)).is_ok());
    assert!(check_shear(Some(-0.0)).is_ok());
}

#[test]
fn report_runs() {
    let report = sign_report();
    assert_eq!(report.matches("\"refused\":true").count(), 24);
    assert_eq!(report.matches("\"refused\":false").count(), 8);
}

#[test]
#[should_panic(expected = "sentinel requires two different native orders across the edge")]
fn crossing_rejects_the_wrong_side_of_a_patch_edge() {
    let orders = crate::propagation::orders("first", 1024).unwrap();
    let [west, _] = super::patch_edges("first").unwrap();
    // The two faces outside this edge both have order two.
    super::Crossing::new(&orders, [west - 1, west]);
}
