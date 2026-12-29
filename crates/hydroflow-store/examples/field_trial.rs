//! Storage-only trial using synthetic data and a fixture manifest.
use hydroflow_model::{
    contract::Count,
    manifest::{FloatPrecision, RunManifest},
    study::{DummyWarning, Edge, FieldName, Numerics, Study},
};
use hydroflow_store::{ArchiveWriter, FieldFrame, RunArchive};
use std::{env, error::Error, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(
        env::args_os()
            .nth(1)
            .ok_or("supply a new trial directory")?,
    );
    fs::create_dir(&root)?;
    let mut study: Study =
        serde_json::from_str(include_str!("../../hydroflow-model/examples/dummy.json"))?;
    let grid = &mut study.domain.grid;
    grid.columns = Count::new(400)?;
    grid.rows = Count::new(600)?;
    for segment in &mut study.conditions.boundaries {
        segment.end_index_exclusive = match segment.edge {
            Edge::North | Edge::South => grid.columns,
            Edge::East | Edge::West => grid.rows,
        };
    }
    study.numerics = Numerics::Dummy {
        warning: DummyWarning::Disabled {},
        time_step_s: study.conditions.duration_s,
    };
    study.outputs.every_steps = Count::new(1)?;
    study.validate()?;
    let mut manifest: RunManifest =
        serde_json::from_str(include_str!("../../hydroflow-model/examples/manifest.json"))?;
    manifest.artefacts.clear();
    manifest.engine.precision = FloatPrecision::F32;
    let path = root.join(manifest.run_id.as_str());
    let mut writer = ArchiveWriter::new(
        &root,
        manifest.run_id.clone(),
        &study,
        manifest.engine.precision,
    )?;
    let names = [
        FieldName::DummySignal,
        FieldName::DummyEastComponent,
        FieldName::DummyNorthComponent,
    ];
    for frame in 0..2 {
        let values = [0, 1, 2].map(|variable| {
            let start = 250_000 * (1 + frame * 3 + variable);
            (start..start + 240_000)
                .map(|i| f64::from(i) * 0.0625)
                .collect::<Vec<_>>()
        });
        let slices = [0, 1, 2].map(|v| (names[v], values[v].as_slice()));
        writer.append_frame(FieldFrame {
            elapsed_s: frame * study.conditions.duration_s.get(),
            values: &slices,
        })?;
    }
    writer.append_event(&serde_json::json!({"kind":"synthetic_storage_trial"}))?;
    writer.finish(manifest)?;
    let archive = RunArchive::open(&path)?;
    let reader = archive.fields().ok_or("missing field reader")?;
    assert_eq!(reader.frame_count(), 2);
    let mut matched = 0;
    for frame in 0..2 {
        for (variable, name) in names.into_iter().enumerate() {
            let field = reader.read_frame(name, frame)?;
            assert_eq!(field.len(), 240_000);
            for (i, sample) in field.iter().enumerate() {
                let code = 250_000 * (frame * 3 + variable + 1) + i;
                assert_eq!(sample.to_bits(), (code as f64 / 16.0).to_bits());
            }
            matched += field.len();
        }
    }
    println!(
        "Verified {matched} synthetic f32 values, {} bytes",
        matched * 4
    );
    Ok(())
}
