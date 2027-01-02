use hydroflow_model::{
    ModelError,
    coordinates::{EpsgCode, ProjectedPoint, VerticalDatum},
    units::{Metres, Seconds},
};

#[test]
fn si_quantities_reject_non_finite_values() {
    for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            Metres::new(number),
            Err(ModelError::NonFinite { .. })
        ));
        assert!(matches!(
            Seconds::new(number),
            Err(ModelError::NonFinite { .. })
        ));
    }
}

#[test]
fn projected_positions_allow_negative_components_and_elapsed_time_starts_at_zero() {
    let point = ProjectedPoint {
        easting: Metres::new(-12.5).unwrap(),
        northing: Metres::new(0.5).unwrap(),
    };

    assert_eq!(point.easting.get(), -12.5);
    assert_eq!(point.northing.get(), 0.5);
    assert_eq!(Seconds::new(-0.5), Err(ModelError::NegativeElapsedTime));
    assert_eq!(Seconds::new(0.0).unwrap().get(), 0.0);
    assert_eq!(Seconds::new(0.5).unwrap().get(), 0.5);
}

#[test]
fn elevation_comparison_requires_matching_known_datums() {
    assert_eq!(EpsgCode::new(0), Err(ModelError::ZeroEpsgCode));
    let code = EpsgCode::new(5101).unwrap();
    assert_eq!(code.get(), 5101);
    let known = VerticalDatum::Epsg(code);
    let different = VerticalDatum::Epsg(EpsgCode::new(5103).unwrap());
    let unknown = VerticalDatum::Unknown;

    assert_eq!(known.require_compatible(known), Ok(()));
    assert_eq!(
        known.require_compatible(different),
        Err(ModelError::MismatchedVerticalDatums)
    );
    for (left, right) in [(known, unknown), (unknown, known), (unknown, unknown)] {
        assert_eq!(
            left.require_compatible(right),
            Err(ModelError::UnknownVerticalDatum)
        );
    }
}

#[test]
fn advice_of_any_length_gives_a_label() {
    use hydroflow_model::contract::Label;
    for text in ["", "\n", "é", &"é".repeat(160), &"é ".repeat(900), "a\tb"] {
        assert!(Label::new(Label::advice(text).as_str()).is_ok(), "{text}");
    }
    let whole = "é".repeat(160);
    assert_eq!(Label::advice(&whole), Label::new(&whole).unwrap());
}
