use hydroflow_model::contract::{
    Count, Finite, Index, Label, MAX_SAFE_INTEGER, Positive, SafeUint, Timestamp, Version1,
};
use serde_json::{from_str, to_string};

#[test]
fn integer_tokens_obey_their_wire_bounds() {
    assert_eq!(to_string(&Version1).unwrap(), "1");
    assert!(
        from_str::<Version1>("2")
            .unwrap_err()
            .to_string()
            .contains("unsupported schema_version")
    );
    for token in ["0", "-1", "1.0", "1e0", "null", "true", "\"1\""] {
        assert!(from_str::<Version1>(token).is_err());
        assert!(from_str::<Count>(token).is_err());
    }
    assert_eq!(from_str::<Index>("0").unwrap().get(), 0);
    assert_eq!(from_str::<Count>("4294967295").unwrap().get(), u32::MAX);
    assert!(from_str::<Count>("4294967296").is_err());
    assert_eq!(
        from_str::<SafeUint>("9007199254740991").unwrap().get(),
        MAX_SAFE_INTEGER
    );
    assert!(from_str::<SafeUint>("9007199254740992").is_err());
}

#[test]
fn binary64_round_trips_bit_for_bit() {
    for number in [
        0.0,
        -0.0,
        f64::MIN,
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        0.12345678901234568,
        0.8455124082255701,
    ] {
        let wire = to_string(&Finite::new(number).unwrap()).unwrap();
        assert_eq!(
            from_str::<Finite>(&wire).unwrap().get().to_bits(),
            number.to_bits()
        );
    }
    for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(Finite::new(number).is_err());
        assert!(Positive::new(number).is_err());
    }
    assert!(Positive::new(0.0).is_err());
    assert!(Positive::new(-1.0).is_err());
    assert!(from_str::<Positive>("1e400").is_err());
}

#[test]
fn timestamps_have_one_ordered_utc_representation() {
    let second = Timestamp::new("2000-02-29T23:59:59Z").unwrap();
    assert_eq!(second.as_str(), "2000-02-29T23:59:59.000Z");
    assert!(second < Timestamp::new("2000-02-29T23:59:59.001Z").unwrap());
    for invalid in [
        "1900-02-29T00:00:00Z",
        "2024-02-30T00:00:00Z",
        "2026-04-31T00:00:00Z",
        "2026-02-01T24:00:00Z",
        "2026-02-01T00:00:60Z",
        "2026-02-01T00:00:00+01:00",
        "2000-01-01T00:00:00.01Z",
        "2000-01-01T00:00:00Z\n",
        "2000-01-01T00:00:éZ",
    ] {
        assert!(Timestamp::new(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn labels_count_characters_and_refuse_controls() {
    assert!(Label::new(&"é".repeat(160)).is_ok());
    assert!(Label::new(&"é".repeat(161)).is_err());
    for invalid in ["", "  ", "\n", "a\0b", "abc\t"] {
        assert!(Label::new(invalid).is_err());
    }
}

#[test]
fn a_source_date_keeps_only_what_the_source_says() {
    use hydroflow_model::terrain_import::SourceDate;
    for known in ["2026", "2026-03", "2026-03-13", "2024-02-29"] {
        assert_eq!(SourceDate::new(known).unwrap().as_str(), known);
    }
    for wrong in ["", "0000", "2026-13", "2026-3", "2026-02-30"] {
        assert!(SourceDate::new(wrong).is_err(), "{wrong}");
    }
}
