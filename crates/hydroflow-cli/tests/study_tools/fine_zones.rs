//! From a study file and a GeoTIFF to the depths of the fine cells.

use std::io::Cursor;

use super::*;
use hydroflow_app::model::study::Study;
use hydroflow_geo::{MapRaster, write_map};

const WEST: f64 = 700_000.0;
const SOUTH: f64 = 6_600_000.0;
/// Size of the domain from west to east and from south to north, m.
const SIZE: [u32; 2] = [64, 40];

/// A valley with a river bed and small bumps, by distance from the south-west corner.
fn ground(x: f64, y: f64) -> f64 {
    2.0 - 0.01 * x + ((y - 20.0) / 14.0).powi(2) + 0.1 * (0.9 * x).sin() * (0.7 * y).cos()
}

/// Elevations of cells of `side` metres from north to south.
fn cells(side: u32) -> Vec<f64> {
    let middle = |k: u32| (f64::from(k) + 0.5) * f64::from(side);
    let rows = (0..SIZE[1] / side).rev();
    rows.flat_map(|j| (0..SIZE[0] / side).map(move |i| ground(middle(i), middle(j))))
        .collect()
}

pub(super) fn study() -> Value {
    let mut study: Value = serde_json::from_str(include_str!(
        "../../../hydroflow-model/examples/hydraulic.json"
    ))
    .unwrap();
    let (columns, rows) = (SIZE[0] / 4, SIZE[1] / 4);
    let grid = &mut study["domain"]["grid"];
    grid["columns"] = json!(columns);
    grid["rows"] = json!(rows);
    grid["origin_easting_m"] = json!(WEST);
    grid["origin_northing_m"] = json!(SOUTH + 40.0);
    grid["cell_width_m"] = json!(4.0);
    grid["cell_height_m"] = json!(4.0);
    let bed = cells(4);
    let depth: Vec<_> = bed.iter().map(|b| (2.5 - b).max(0.0)).collect();
    let still = vec![0.0; bed.len()];
    study["domain"]["terrain"]["elevation_m"] = json!(bed);
    study["domain"]["probes"] = json!([
        {"id": "Far", "point": {"easting_m": WEST + 2.0, "northing_m": SOUTH + 20.0}},
        {"id": "Mill", "point": {"easting_m": WEST + 30.5, "northing_m": SOUTH + 20.5}},
    ]);
    study["domain"]["refinement"] = json!({"zones": [{
        "id": "Mill", "level": 2,
        "outline": [[WEST + 25.0, SOUTH + 13.0], [WEST + 39.0, SOUTH + 13.0], [WEST + 33.0, SOUTH + 27.0]],
    }]});
    study["conditions"]["duration_s"] = json!(20);
    study["conditions"]["initial"] = json!({"depth_m": depth, "qx_m2_s": still, "qy_m2_s": still});
    for (edge, count) in [columns, rows, columns, rows].into_iter().enumerate() {
        study["conditions"]["boundaries"][edge]["end_index_exclusive"] = json!(count);
    }
    let side = |value: Value| json!({"kind": "hydraulic", "value": value});
    study["conditions"]["boundaries"][1]["condition"] =
        side(json!({"level": {"stage_m": {"constant": 2.4}}}));
    study["conditions"]["boundaries"][3]["condition"] =
        side(json!({"discharge": {"inflow_m2_s": {"constant": 0.3}}}));
    study["numerics"]["scheme"] = json!({"kind": "staggered"});
    study["numerics"]["manning"]["zone_ids"] = json!(vec![0; bed.len()]);
    study["outputs"]["every_steps"] = json!(10);
    study
}

/// The ground at 1 m, and how to read it.
fn write_ground(workspace: &Workspace, name: &str, rise: f64) {
    let mut grid = study()["domain"]["grid"].clone();
    grid["columns"] = json!(SIZE[0]);
    grid["rows"] = json!(SIZE[1]);
    grid["cell_width_m"] = json!(1.0);
    grid["cell_height_m"] = json!(1.0);
    grid["origin_easting_m"] = json!(WEST + rise);
    let values: Vec<_> = cells(1).into_iter().map(Some).collect();
    let raster = MapRaster {
        grid: &serde_json::from_value(grid).unwrap(),
        crs: serde_json::from_value::<Study>(study())
            .unwrap()
            .domain
            .projected_crs,
        description: "Ground",
        unit: "m",
        values: &values,
    };
    let mut bytes = Cursor::new(Vec::new());
    write_map(&raster, &mut bytes).unwrap();
    let mut bytes = bytes.into_inner();
    // The import refuses the GDAL metadata of an exported map: docs/science/limits.md. So this file
    // is not one that the product wrote. Its tag, 42112, takes an unused number to stand for a
    // raster from another source, and nothing here shows that an exported map can be read back.
    let tag = [0x80, 0xA4, 2, 0];
    let at = bytes.windows(4).position(|window| window == tag).unwrap();
    bytes[at] -= 1;
    fs::write(workspace.0.join(name), bytes).unwrap();
}

#[test]
fn a_study_with_a_zone_runs_from_its_file_to_its_fine_depths() {
    let workspace = Workspace::new();
    fs::write(workspace.0.join("zone.json"), study().to_string()).unwrap();
    write_ground(&workspace, "ground.tif", 0.0);
    write_ground(&workspace, "shifted.tif", 0.5);
    let options = json!({
        "source": "Synthetic", "licence": "Public domain", "source_date": "2026-01-01",
        "vertical_reference": {"epsg": 5720, "evidence": "Synthetic"},
    });
    fs::write(workspace.0.join("options.json"), options.to_string()).unwrap();

    let read = |raster: &str| {
        workspace.execute(&[
            "zone-ground",
            "zone.json",
            raster,
            "options.json",
            "fine.json",
        ])
    };
    diagnostic(&read("shifted.tif"), 3, "do not line up");
    let mut adrift = study();
    adrift["domain"]["vertical_datum"] = json!({"kind": "unknown"});
    fs::write(workspace.0.join("adrift.json"), adrift.to_string()).unwrap();
    let command = [
        "zone-ground",
        "adrift.json",
        "ground.tif",
        "options.json",
        "never.json",
    ];
    diagnostic(&workspace.execute(&command), 3, "known vertical datum");
    let fit = output_json(&read("ground.tif"), 0);
    assert_eq!(fit["ground_sample_m"], 1.0);
    diagnostic(&read("ground.tif"), 5, "output already exists");

    // The estimate states how the outline was rounded and what it costs.
    let estimate = output_json(&workspace.execute(&["estimate", "fine.json"]), 0);
    let told = &estimate["refinement"]["fit"];
    assert_eq!(told, &fit);
    assert_eq!(told["zones"][0]["drawn_area_m2"], 98.0);
    let refined = told["refined_cells"].as_u64().unwrap();
    let added = told["transition_cells"].as_u64().unwrap();
    assert_eq!(told["computed_cells"], 160 + 15 * refined + 3 * added);
    // Level 2 divides the side by four.
    let ratio = &estimate["refinement"]["work_ratio"];
    let cells = told["computed_cells"].as_f64().unwrap() / 160.0;
    assert_eq!(ratio, &json!({"low": cells, "high": 4.0 * cells}));
    let said = estimate["assumptions"].to_string();
    for part in ["98 m2 drawn", "without them", "one level at most"] {
        assert!(said.contains(part), "{said}");
    }

    let run = workspace.in_root(&["run", "fine.json"]);
    let manifest = output_json(&run, 0);
    assert_eq!(manifest["state"], "completed");
    let gap = manifest["diagnostics"]["relative_residual"]
        .as_f64()
        .unwrap();
    println!("relative residual: {gap:e}");
    assert!(gap.abs() <= 1e-12, "{gap:e}");
    // What holds for every zone takes one sentence, shown after those of this run.
    let general = "warning: Fine zones: see docs/contracts/fine-zones.md";
    let (specific, _) = stderr(&run).split_once(general).unwrap();
    for part in ["cells computed", "finer ground differs"] {
        assert!(specific.contains(part), "{specific}");
    }
    assert!(stderr(&run).contains("divided cells give means"));

    let id = run_id(&manifest);
    let export = |kind: &str, file: &str| workspace.in_root(&["export", kind, id, file]);
    let receipt = output_json(&export("refined", "fine.csv"), 0);
    diagnostic(&export("refined", "fine.csv"), 5, "output already exists");
    let table = fs::read_to_string(workspace.0.join("fine.csv")).unwrap();
    let lines: Vec<Vec<f64>> = (table.lines().skip(1))
        .map(|line| {
            line.split(',')
                .map(|value| value.parse().unwrap())
                .collect()
        })
        .collect();
    assert_eq!(lines.len() as u64, 16 * refined + 4 * added);
    assert_eq!(receipt["cells"], lines.len());
    // A cell of 1 m takes the elevation of its sample, and its place.
    for line in lines.iter().filter(|line| line[2] == 1.0) {
        assert_eq!(line[4], ground(line[0] - WEST, line[1] - SOUTH));
        assert!(line[5] >= line[6]);
    }
    // The probe in the zone has its own fine depth, the other one has none.
    output_json(&export("series", "series.csv"), 0);
    let series = fs::read_to_string(workspace.0.join("series.csv")).unwrap();
    assert!(!series.contains("probe_0_refined_depth_m"));
    let row = (series.lines().rev())
        .find(|line| line.contains("probe_1_refined_depth_m"))
        .unwrap();
    let here = |line: &&Vec<f64>| line[0] == WEST + 30.5 && line[1] == SOUTH + 20.5;
    let depth = lines.iter().find(here).unwrap()[6];
    assert!(row.contains(&format!(",{depth},")), "{row} {depth}");

    // Without a finer ground the run says that it adds no detail.
    let plain = output_json(&workspace.in_root(&["run", "zone.json"]), 0);
    assert!(
        plain["warnings"]
            .to_string()
            .contains("no finer ground was given")
    );
    serde_json::from_value::<Study>(study())
        .unwrap()
        .validate()
        .unwrap();
}
