use serde_json::{Value, json};

use super::*;
use crate::{
    contract::{Finite, Positive},
    coordinates::{EpsgCode, PixelRegistration, RowOrder},
    study::{OriginCorner, Study},
};

const WEST: f64 = 700_000.25;
const NORTH: f64 = 6_600_000.75;

fn study() -> Study {
    serde_json::from_str(include_str!("../../examples/dummy.json")).unwrap()
}

fn point(x_from_west: f64, y_from_north: f64) -> StudyPoint {
    StudyPoint {
        easting_m: Finite::new(WEST + x_from_west).unwrap(),
        northing_m: Finite::new(NORTH - y_from_north).unwrap(),
    }
}

fn register(domain: &mut Domain, excluded: Vec<bool>) {
    domain.exclusion_mask = Some(Box::new(ExclusionMask {
        registration: ExclusionMaskRegistration::Registered {
            projected_crs: domain.projected_crs,
            grid: domain.grid.clone(),
        },
        provenance: ExclusionMaskProvenance {
            source: Label::new("Synthetic mask fixture").unwrap(),
            description: Label::new("Selected grid cells for the applicability test").unwrap(),
            source_sha256: None,
        },
        excluded,
    }));
}

fn unverified(reason: ProbeApplicabilityReason) -> ProbeApplicability {
    ProbeApplicability::Unverified { reason }
}

#[test]
fn classifies_closed_cell_union_in_both_grid_orders_and_registrations() {
    let rows = [
        [true, true, false, false],
        [true, true, false, false],
        [false, false, false, true],
    ];
    for row_order in [RowOrder::NorthToSouth, RowOrder::SouthToNorth] {
        for pixel_registration in [PixelRegistration::CellCorner, PixelRegistration::CellCentre] {
            let mut study = study();
            let domain = &mut study.domain;
            let mut storage_rows = rows;
            if row_order == RowOrder::SouthToNorth {
                storage_rows.reverse();
                domain.grid.origin_corner = OriginCorner::SouthWest;
                domain.grid.origin_northing_m = Finite::new(NORTH - 7.5).unwrap();
            }
            domain.grid.row_order = row_order;
            domain.grid.pixel_registration = pixel_registration;
            if pixel_registration == PixelRegistration::CellCentre {
                let dy = if row_order == RowOrder::NorthToSouth {
                    -1.25
                } else {
                    1.25
                };
                domain.grid.origin_easting_m = Finite::new(WEST + 1.25).unwrap();
                domain.grid.origin_northing_m =
                    Finite::new(domain.grid.origin_northing_m.get() + dy).unwrap();
            }
            register(domain, storage_rows.into_iter().flatten().collect());
            study.validate().unwrap();

            use ExclusionPosition::{Edge, Inside};
            use ProbeApplicability::{Excluded, OutsideMask};
            for (x, y, expected) in [
                (1.25, 1.25, Excluded { position: Inside }),
                (2.50, 2.50, Excluded { position: Inside }),
                (5.00, 1.25, Excluded { position: Edge }),
                (5.00, 5.00, Excluded { position: Edge }),
                (0.00, 0.00, Excluded { position: Edge }),
                (10.0, 7.50, Excluded { position: Edge }),
                (6.25, 5.00, OutsideMask {}),
                (10.0, 0.00, OutsideMask {}),
                (
                    -0.01,
                    0.00,
                    unverified(ProbeApplicabilityReason::OutsideDomain),
                ),
            ] {
                assert_eq!(study.domain.probe_applicability(point(x, y)), expected);
            }
            let beside_edge = StudyPoint {
                easting_m: Finite::new((WEST + 5.0).next_up()).unwrap(),
                ..point(5.0, 1.25)
            };
            assert_eq!(
                study.domain.probe_applicability(beside_edge),
                OutsideMask {}
            );
        }
    }
}

#[test]
fn missing_and_explicitly_uncertain_registration_are_unverified() {
    let mut study = study();
    let original = serde_json::to_string(&study).unwrap();
    assert!(!original.contains("exclusion_mask"));
    assert_eq!(
        study.domain.probe_applicability(point(0.0, 0.0)),
        unverified(ProbeApplicabilityReason::MissingMask)
    );

    register(&mut study.domain, vec![false; 12]);
    let mask = study.domain.exclusion_mask.as_mut().unwrap();
    mask.registration = ExclusionMaskRegistration::Unverified {
        reason: Label::new("Source CRS unavailable").unwrap(),
    };
    study.validate().unwrap();
    assert_eq!(
        study.domain.probe_applicability(point(0.0, 0.0)),
        unverified(ProbeApplicabilityReason::Registration)
    );
}

#[test]
fn malformed_rasters_and_mismatched_crs_or_grid_never_clear_a_probe() {
    let mut study = study();
    register(&mut study.domain, vec![false; 12]);
    let registered = serde_json::to_value(&study).unwrap();
    for (field, value) in [
        ("/excluded", json!([false])),
        ("/registration/projected_crs/epsg", json!(32631)),
        ("/registration/grid/origin_easting_m", json!(700_002.75)),
        ("/registration/grid/row_order", json!("south_to_north")),
        (
            "/registration/grid/pixel_registration",
            json!("cell_centre"),
        ),
    ] {
        let mut candidate = registered.clone();
        *candidate
            .pointer_mut(&format!("/domain/exclusion_mask{field}"))
            .unwrap() = value;
        let candidate: Study = serde_json::from_value(candidate).unwrap();
        assert!(
            candidate
                .validate()
                .unwrap_err()
                .to_string()
                .contains("domain.exclusion_mask")
        );
        assert_eq!(
            candidate.domain.probe_applicability(point(0.0, 0.0)),
            unverified(ProbeApplicabilityReason::Registration)
        );
    }
    for (field, value) in [
        ("", Value::Null),
        ("/excluded", json!([null])),
        ("/provenance/source", json!("  ")),
        ("/registration", json!({"kind":"registered"})),
    ] {
        let mut candidate = registered.clone();
        *candidate
            .pointer_mut(&format!("/domain/exclusion_mask{field}"))
            .unwrap() = value;
        assert!(serde_json::from_value::<Study>(candidate).is_err());
    }
}

#[test]
fn rejects_registration_when_grid_edges_collapse_at_large_coordinates() {
    let mut study = study();
    study.domain.grid.origin_easting_m = Finite::new(9_007_199_254_740_994.0).unwrap();
    study.domain.grid.cell_width_m = Positive::new(1.5).unwrap();
    study.validate().unwrap();
    register(&mut study.domain, vec![false; 12]);
    assert!(
        study
            .validate()
            .unwrap_err()
            .to_string()
            .contains("distinct grid edges")
    );
    assert_eq!(
        study.domain.probe_applicability(point(0.0, 0.0)),
        unverified(ProbeApplicabilityReason::Registration)
    );
}

#[test]
fn applicability_uses_explicit_wire_statuses_and_swe_conversion_preserves_physics() {
    assert_eq!(
        serde_json::to_value(ProbeApplicability::Excluded {
            position: ExclusionPosition::Edge
        })
        .unwrap(),
        json!({"status":"excluded", "position":"edge"})
    );
    assert_eq!(
        serde_json::to_value(ProbeApplicability::OutsideMask {}).unwrap(),
        json!({"status":"outside_mask"})
    );
    assert_eq!(
        serde_json::to_value(unverified(ProbeApplicabilityReason::MissingMask)).unwrap(),
        json!({"status":"unverified", "reason":"missing_mask"})
    );

    let mut study: Study =
        serde_json::from_str(include_str!("../../examples/hydraulic.json")).unwrap();
    let baseline = study.hydraulic_study().unwrap();
    let cells = study.domain.grid.cell_count() as usize;
    register(&mut study.domain, vec![true; cells]);
    let encoded = serde_json::to_string(&study).unwrap();
    let decoded: Study = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded, study);
    assert_eq!(decoded.hydraulic_study().unwrap(), baseline);

    study.domain.projected_crs.epsg = EpsgCode::new(32631).unwrap();
    assert!(study.hydraulic_study().is_err());
}
