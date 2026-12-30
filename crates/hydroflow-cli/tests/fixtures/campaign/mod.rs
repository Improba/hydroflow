use std::{f64::consts::TAU, fs, path::Path};

use serde_json::{Value, json};

pub const ENTRIES: [(&str, &str); 2] = [
    ("baseline", "studies/baseline.json"),
    ("rougher", "studies/rougher.json"),
];

pub fn campaign(entries: &[(&str, &str)]) -> Value {
    json!({
        "schema_version": 1,
        "max_parallel": 1,
        "runs": entries.iter().map(|(id, study)| json!({"id": id, "study": study})).collect::<Vec<_>>(),
    })
}

pub fn write(bundle: &Path) {
    fs::create_dir_all(bundle.join("studies")).unwrap();
    let mut study = baseline();
    for ((_, path), n) in ENTRIES.into_iter().zip([0.03, 0.04]) {
        study["numerics"]["manning"]["default"]["n"] = json!(n);
        write_json(&bundle.join(path), &study);
    }
    write_json(&bundle.join("campaign.json"), &campaign(&ENTRIES));
}

pub fn write_json(path: &Path, value: &Value) {
    fs::write(path, format!("{value}\n")).unwrap();
}

fn baseline() -> Value {
    let source = include_str!("../../../../hydroflow-model/examples/hydraulic.json");
    let mut study: Value = serde_json::from_str(source).unwrap();
    let mut elevation = Vec::new();
    let mut depth = Vec::new();
    const SIDE: usize = 64;
    // The frozen A03 formulas use distances from the southwest corner.
    // Product studies store the north row first.
    for row in (0..SIDE).rev() {
        let y = row as f64 + 0.5;
        for column in 0..SIDE {
            let x = column as f64 + 0.5;
            let bed = if (44.0..50.0).contains(&x) && (10.0..16.0).contains(&y) {
                2.5
            } else {
                let radius = (x - 20.0).hypot(y - 40.0);
                0.5 * (TAU * x / 64.0).sin() * (TAU * y / 32.0).cos()
                    + if x > 40.0 { 0.3 } else { 0.0 }
                    + (3.0 * (1.0 - radius / 12.0)).max(0.0)
            };
            let wet = (x - 32.0).powi(2) + (y - 20.0).powi(2) < 100.0;
            elevation.push(bed);
            depth.push(if wet { (4.0 - bed).max(0.0) } else { 0.0 });
        }
    }

    study["name"] = json!("A03-derived campaign fixture");
    let grid = &mut study["domain"]["grid"];
    grid["columns"] = json!(SIDE);
    grid["rows"] = json!(SIDE);
    grid["cell_width_m"] = json!(1.0);
    grid["cell_height_m"] = json!(1.0);
    study["domain"]["terrain"]["elevation_m"] = json!(elevation);
    study["conditions"]["initial"] = json!({
        "depth_m": depth,
        "qx_m2_s": vec![0.0; SIDE * SIDE],
        "qy_m2_s": vec![0.0; SIDE * SIDE],
    });
    for boundary in study["conditions"]["boundaries"].as_array_mut().unwrap() {
        boundary["end_index_exclusive"] = json!(SIDE);
    }
    study["conditions"]["duration_s"] = json!(4);
    study["outputs"]["every_steps"] = json!(2);
    study["numerics"]["threads"] = json!(2);
    study["numerics"]["manning"] = json!({
        "default": {"n": 0.03, "source": "Uniform synthetic A03 campaign roughness"},
        "zones": [],
        "zone_ids": [],
    });
    study
}
