//! What reads a divided cell: probes, references of the ground and the report of each zone.

use super::*;

/// Position of the fine cell of 2 m with this south-west corner, by its order in the division.
fn fine_cell(study: &Study, [x, y]: [f64; 2]) -> usize {
    let division = study.hydraulic_study().unwrap().division.unwrap();
    let [column, row] = [x, y].map(|at| (at / 4.0) as usize);
    let half = [x, y].map(|at| usize::from(at % 4.0 >= 2.0));
    division.starts([8, 6])[row * 8 + column] + half[1] * 2 + half[0]
}

#[test]
fn a_probe_on_a_shared_limit_follows_the_rule_of_the_study_cells() {
    // The divided cell goes from 12 to 16 m east and from 8 to 12 m north.
    let mut study = parse(with(json!({"zones": [zone(&INSIDE, 1)]})));
    let mut expect = |at: [f64; 2], corner: [f64; 2]| {
        let point = json!({"easting_m": WEST + at[0], "northing_m": SOUTH + at[1]});
        study.domain.probes =
            serde_json::from_value(json!([{"id": "Mill", "point": point}])).unwrap();
        let found = study.refined_probes(&study.hydraulic_study().unwrap());
        assert_eq!(found, [(0, fine_cell(&study, corner))], "{at:?}");
    };
    // Inside each part.
    for corner in [[12.0, 8.0], [14.0, 8.0], [12.0, 10.0], [14.0, 10.0]] {
        expect(corner.map(|at| at + 1.0), corner);
    }
    // An edge goes to the cell stored last: the eastern one, and the southern one.
    expect([14.0, 9.0], [14.0, 8.0]);
    expect([13.0, 10.0], [12.0, 8.0]);
    expect([14.0, 10.0], [14.0, 8.0]);
    // The sides of the study cell itself: west and north edges belong to it.
    expect([12.0, 9.0], [12.0, 8.0]);
    expect([13.0, 12.0], [12.0, 10.0]);
}

#[test]
fn the_ground_of_the_zones_uses_the_vertical_reference_of_the_study() {
    let study = |datum: Value, reference: Option<u32>| {
        let mut study = with(json!({"zones": [zone(&INSIDE, 1)], "ground": ground(0, 8)}));
        study["domain"]["vertical_datum"] = datum;
        let mut provenance = json!({
            "source": "Synthetic", "licence": "Public domain", "source_date": "2026-01-01",
            "input_sha256": "a".repeat(64), "raster_sha256": "b".repeat(64),
            "horizontal_reference": "epsg_geo_key", "transformations": [],
        });
        if let Some(epsg) = reference {
            provenance["vertical_reference"] = json!({"epsg": epsg, "evidence": "Synthetic"});
        }
        study["domain"]["refinement"]["ground"]["provenance"] = provenance;
        parse(study).validate()
    };
    let epsg = |code: u32| json!({"kind": "epsg", "epsg": code});
    study(epsg(5720), Some(5720)).unwrap();
    // A raster that names its own reference is accepted by the import in EPSG:5720 only.
    study(epsg(5720), None).unwrap();
    for (datum, reference, why) in [
        (epsg(5720), Some(5711), "same vertical datum"),
        (epsg(5711), None, "same vertical datum"),
        (
            json!({"kind": "unknown"}),
            Some(5720),
            "known vertical datum",
        ),
    ] {
        let error = study(datum, reference).unwrap_err().to_string();
        assert!(error.contains(why), "{error}");
    }
}

#[test]
fn zones_that_overlap_report_the_cells_really_used() {
    let mut finer = zone(&INSIDE, 2);
    finer["id"] = json!("Finer");
    // The wide zone also touches the next study cell to the east.
    let wide = [[13.0, 9.0], [19.0, 9.0], [19.0, 11.0]];
    let mut wide = zone(&wide, 1);
    wide["id"] = json!("Wide");
    let study = parse(with(json!({"zones": [zone(&INSIDE, 1), finer, wide]})));
    let report = study.refined_study().unwrap().1.unwrap();
    let told: Vec<_> = (report.zones.iter())
        .map(|zone| (zone.cell_side_m, zone.finer_cells, zone.smallest_cell_m))
        .collect();
    assert_eq!(told, [(2.0, 1, 1.0), (1.0, 0, 1.0), (2.0, 1, 1.0)]);
}
