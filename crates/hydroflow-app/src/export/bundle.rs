use std::io::{BufReader, BufWriter, Read, Seek, Write};

use hydroflow_model::{
    manifest::{ArtefactKind, RunArtefact, Sha256},
    study::Model,
};
use hydroflow_store::RunArchive;
use serde::Serialize;
use zip::{CompressionMethod, ZipWriter, result::ZipError, write::SimpleFileOptions};

use super::{ExportKind, ExportLabel};
use crate::{Error, Result};

#[derive(Serialize)]
struct Package<'a> {
    schema_version: u32,
    #[serde(flatten)]
    label: ExportLabel,
    model: Model,
    resolved_study_sha256: &'a Sha256,
    stored_frames: usize,
    scheduled_frames: u32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    field_artefacts: Vec<&'a RunArtefact>,
}

pub(super) fn write(
    kind: ExportKind,
    archive: &RunArchive,
    output: impl Write + Seek,
) -> Result<()> {
    let study = archive.study();
    let run = archive.manifest();
    let package = Package {
        schema_version: 1,
        label: ExportLabel::from_run(kind, run),
        model: run.model,
        resolved_study_sha256: &run.resolved_study_sha256,
        stored_frames: archive.fields().map_or(0, |fields| fields.frame_count()),
        scheduled_frames: study.step_count() / study.outputs.every_steps.get() + 1,
        field_artefacts: if kind == ExportKind::Fields {
            run.artefacts
                .iter()
                .filter(|entry| entry.kind == ArtefactKind::Field)
                .collect()
        } else {
            Vec::new()
        },
    };

    let mut zip = ZipWriter::new(BufWriter::new(output));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .unix_permissions(0o644);
    zip.start_file("export.json", options).map_err(zip_error)?;
    serde_json::to_writer(&mut zip, &package)?;
    zip.write_all(b"\n")?;

    for entry in &run.artefacts {
        let name = match kind {
            ExportKind::Fields if entry.kind == ArtefactKind::Field => {
                entry.path.as_str().to_owned()
            }
            ExportKind::Study => format!("run/{}", entry.path.as_str()),
            _ => continue,
        };
        zip.start_file(
            name,
            options.large_file(entry.size_bytes.get() >= u64::from(u32::MAX)),
        )
        .map_err(zip_error)?;
        archive.copy_artefact(&entry.path, &mut zip)?;
    }
    if kind == ExportKind::Study {
        zip.start_file("run/manifest.json", options)
            .map_err(zip_error)?;
        serde_json::to_writer_pretty(&mut zip, run)?;
        zip.write_all(b"\n")?;
    }
    zip.finish().map_err(zip_error)?.flush()?;
    Ok(())
}

pub(super) fn read_label(mut file: impl Read) -> Result<ExportLabel> {
    let entry = zip::read::read_zipfile_from_stream(&mut file)
        .map_err(zip_error)?
        .filter(|entry| entry.name() == "export.json")
        .ok_or_else(|| Error::invalid("export package has no leading metadata file"))?;
    let label: ExportLabel = serde_json::from_reader(BufReader::new(entry))?;
    if label.kind == ExportKind::Series {
        return Err(Error::invalid("export package has an inconsistent kind"));
    }
    Ok(label)
}

fn zip_error(error: ZipError) -> Error {
    match error {
        ZipError::Io(error) => Error::Io(error),
        error => Error::invalid(format!("cannot package export: {error}")),
    }
}
