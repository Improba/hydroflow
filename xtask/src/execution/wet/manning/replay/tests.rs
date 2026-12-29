use super::*;
use crate::execution::wet::manning::verified_inputs;
use crate::model::parse_case;

const CASE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../validation/cases/l07-robustesse/case.toml"
));

#[test]
fn corpus_and_every_draw_match_the_standalone_r0_reference() {
    let case = parse_case(CASE).unwrap();
    let config = Config::new(&case).unwrap();
    let (corpus, draws) = verified_inputs(config).unwrap();
    let reference: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../validation/reports/gates/r0/reproducibility/results.json"
    )))
    .unwrap();
    assert_eq!(reference["l07"]["seed"], config.seed);
    assert_eq!(reference["l07"]["corpus_sha256"], corpus);
    assert_eq!(
        reference["l07"]["draw_sha256_in_index_order"],
        serde_json::json!(draws)
    );
    assert!(
        verified_inputs(Config { seed: SEED + 1 })
            .unwrap_err()
            .contains("R0 replay")
    );
}

#[test]
fn rejects_changed_frozen_setup_before_running_any_draw() {
    for (field, replacement) in [
        ("steps", toml::Value::Integer(1999)),
        ("random_seed", toml::Value::Integer(i64::from(SEED) + 1)),
        ("manning_n_max", toml::Value::Float(0.081)),
        (
            "draw_generator",
            toml::Value::String("lcg32-grid-v2".into()),
        ),
    ] {
        let mut case = parse_case(CASE).unwrap();
        case.setup
            .as_mut()
            .unwrap()
            .insert(field.into(), replacement);
        assert!(Config::new(&case).err().unwrap().contains(field));
    }
}

#[test]
fn anchors_stored_bits_and_zone_mapping_match_integer_inputs() {
    let case = parse_case(CASE).unwrap();
    let config = Config::new(&case).unwrap();
    let cells = config.generator().draw();
    let (run, exact_volume) = config.study(0, &cells).unwrap();
    let study = run.study;
    assert_eq!(study.h.iter().sum::<f64>() * DX * DX, exact_volume);
    assert_eq!(study.h[0].to_bits(), 0);
    assert_eq!(study.qx[0].to_bits(), 0);
    assert_eq!(study.qy[0].to_bits(), 0);
    assert_eq!(study.bed[..2], [0.0, 1.75]);
    assert_eq!(study.h[..3], [0.0, 1.0 / 1024.0, 0.5]);
    assert_eq!(study.qx[..3], [0.0, 1.0 / 1024.0, -0.5]);
    assert_eq!(study.qy[..3], [0.0, -1.0 / 1024.0, 0.5]);
    let effective = study.resolved_manning().unwrap().unwrap();
    let manning = study.manning.unwrap();
    assert_eq!(manning.default.n, 0.015);
    assert!(manning.default.source.contains(CASE_PATH));
    for (i, cell) in cells.iter().enumerate() {
        assert_eq!(manning.zone_ids[i], usize::from(cell.manning - 15));
        assert_eq!(effective[i], f64::from(cell.manning) / 1000.0);
    }
}

#[test]
fn rejects_dry_momentum_out_of_range_roughness_and_broken_anchors() {
    let mut cells = Lcg(SEED).draw();
    cells[0].u = 1;
    assert!(check_ticks(&cells).unwrap_err().contains("dry L07 input"));
    cells[0].u = 0;
    cells[0].manning = 81;
    assert!(check_ticks(&cells).unwrap_err().contains("out-of-range"));
    cells[0].manning = 80;
    cells[1].depth = 2;
    assert!(check_ticks(&cells).unwrap_err().contains("anchors"));
}
