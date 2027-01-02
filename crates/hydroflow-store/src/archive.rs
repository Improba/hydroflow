use std::{
    fs::{self, File},
    io::{self, BufReader, Read, Write},
    path::{self, Path, PathBuf},
    sync::Arc,
};

mod divided;
mod hazard;
mod verified;

use hydroflow_model::{
    contract::SafeUint,
    manifest::{ArtefactKind, FloatPrecision, RelativePath, RunId, RunManifest, RunState, Sha256},
    study::Study,
};
use serde::{Serialize, de::DeserializeOwned};

use crate::{
    EVENTS, Error, FIELDS, FieldFrame, FieldReader, INPUTS, MANIFEST, Result, SERIES, STUDY,
    SeriesSample,
    fields::FieldWriter,
    inventory,
    payloads::{CHECKPOINT, MAXIMA},
    records,
    staging::{Staging, require_absent, sync_directory},
    study_file,
};

/// Streams a run into a private staging directory. Dropping the writer abandons
/// the run. Only `finish` can make it visible under its final name.
pub struct ArchiveWriter {
    run_id: RunId,
    study: Arc<Study>,
    study_hash: Sha256,
    precision: FloatPrecision,
    destination: PathBuf,
    fields: Option<FieldWriter>,
    events: File,
    series: File,
    failed_write: bool,
    staging: Staging,
}

impl ArchiveWriter {
    /// Begins a run that will be published at `parent/run_id`.
    pub fn new(
        parent: &Path,
        run_id: RunId,
        study: &Study,
        precision: FloatPrecision,
    ) -> Result<Self> {
        Self::shared(parent, run_id, Arc::new(study.clone()), precision)
    }

    /// As [`Self::new`], sharing the caller's study instead of copying its arrays.
    pub fn shared(
        parent: &Path,
        run_id: RunId,
        study: Arc<Study>,
        precision: FloatPrecision,
    ) -> Result<Self> {
        study.validate()?;
        let parent = absolute_directory_path(parent)?;
        fs::create_dir_all(&parent)?;
        inventory::check_directory(&parent)?;
        let destination = parent.join(run_id.as_str());
        require_absent(&destination)?;
        let staging = Staging::new(&parent)?;
        let study_hash = study_file::encode(&study, File::create_new(staging.path().join(STUDY))?)?;
        let events = File::create_new(staging.path().join(EVENTS))?;
        let mut series = File::create_new(staging.path().join(SERIES))?;
        series.write_all(records::SERIES_HEADER.as_bytes())?;

        Ok(Self {
            run_id,
            study,
            study_hash,
            precision,
            destination,
            fields: None,
            events,
            series,
            failed_write: false,
            staging,
        })
    }

    pub fn study_sha256(&self) -> &Sha256 {
        &self.study_hash
    }

    /// Appends a scheduled frame for all fields in the study.
    pub fn append_frame(&mut self, frame: FieldFrame<'_>) -> Result<()> {
        self.append_divided_frame(frame, None)
    }

    fn write_frame(&mut self, frame: FieldFrame<'_>, level: Option<&[f64]>) -> Result<()> {
        if self.fields.is_none() {
            self.fields = Some(FieldWriter::new(
                &self.staging.path().join(FIELDS),
                &self.study,
                self.precision,
            )?);
        }
        self.fields
            .as_mut()
            .expect("field writer initialized")
            .append(frame, level)
    }

    /// Appends a JSON object as a single event line. The caller supplies any
    /// event times or other provenance fields.
    pub fn append_event(&mut self, event: &impl Serialize) -> Result<()> {
        let bytes = records::encode_event(event)?;
        let result = self.events.write_all(&bytes).map_err(Error::from);
        self.record_write(result)
    }

    /// Appends a scalar diagnostic sample in emission order.
    pub fn append_series(&mut self, sample: &SeriesSample) -> Result<()> {
        let bytes = records::encode_sample(sample)?;
        let result = self.series.write_all(&bytes).map_err(Error::from);
        self.record_write(result)
    }

    /// Atomically replaces the latest checkpoint in the staging directory.
    /// Only an interrupted run publishes the checkpoint.
    pub fn write_checkpoint(&mut self, bytes: &[u8]) -> Result<()> {
        self.write_checkpoint_with(|output| output.write_all(bytes))
    }

    /// As [`Self::write_checkpoint`], streaming the payload to a buffered file.
    pub fn write_checkpoint_with(
        &mut self,
        write: impl FnOnce(&mut dyn Write) -> io::Result<()>,
    ) -> Result<()> {
        let result = CHECKPOINT.write(self.staging.path(), write);
        self.record_write(result)
    }

    /// Writes the diagnostic maxima payload in the staging directory.
    pub fn write_maxima(&mut self, bytes: &[u8]) -> Result<()> {
        let result = MAXIMA.write(self.staging.path(), |output| output.write_all(bytes));
        self.record_write(result)
    }

    /// Copies the exact verified field and series prefix into a fresh output stream.
    /// The resolved study and field precision must match.
    pub fn copy_prefix(&mut self, parent: &RunArchive) -> Result<()> {
        if self.study_hash != parent.manifest.resolved_study_sha256
            || self.precision != parent.manifest.engine.precision
        {
            return Err(Error::invalid(
                "prefix copy requires an identical resolved study and field precision",
            ));
        }
        if self.fields.is_some()
            || self.series.metadata()?.len() != records::SERIES_HEADER.len() as u64
        {
            return Err(Error::invalid(
                "prefix copy requires empty field and series outputs",
            ));
        }

        let series = parent.read_artefact(SERIES)?;
        let rows = records::series_rows(&series)?;
        let result = self.write_prefix(parent.fields.as_ref(), rows);
        self.failed_write |= result.is_err();
        result
    }

    fn write_prefix(&mut self, source: Option<&FieldReader>, rows: &[u8]) -> Result<()> {
        if let Some(source) = source {
            let mut fields = FieldWriter::new(
                &self.staging.path().join(FIELDS),
                &self.study,
                self.precision,
            )?;
            fields.copy_prefix(source)?;
            self.fields = Some(fields);
        }
        self.series.write_all(rows)?;
        Ok(())
    }

    /// Copies an input into the archive. `path` is relative to the run directory
    /// and must be under `inputs/`. The same path cannot be written twice.
    pub fn add_input(&mut self, path: &RelativePath, mut source: impl Read) -> Result<()> {
        if !inventory::under(path, INPUTS) {
            return Err(Error::invalid("input paths must start with inputs/"));
        }
        let destination = self.staging.path().join(path.as_str());
        let parent = destination.parent().expect("input has a parent directory");
        fs::create_dir_all(parent)?;
        let mut file = File::create_new(destination)?;
        let result = io::copy(&mut source, &mut file)
            .map(|_| ())
            .map_err(Error::from);
        self.record_write(result)
    }

    fn record_write(&mut self, result: Result<()>) -> Result<()> {
        self.failed_write |= matches!(result, Err(Error::Io(_)));
        result
    }

    /// Publishes a terminal run. Storage supplies the study hash, inventories and
    /// field-byte count. A nonempty caller-supplied input inventory is checked
    /// against the copies in the archive.
    pub fn finish(self, mut manifest: RunManifest) -> Result<RunArchive> {
        if self.failed_write {
            return Err(Error::invalid("an archive write failed before publication"));
        }
        if manifest.engine.threads.get() != self.study.threads() {
            return Err(Error::invalid(
                "manifest worker count differs from the writer study",
            ));
        }
        if manifest.model != self.study.model {
            return Err(Error::invalid(
                "manifest model differs from the writer study",
            ));
        }
        if manifest.terrain_metadata != self.study.domain.terrain_metadata {
            return Err(Error::invalid(
                "manifest terrain_metadata differs from the writer study",
            ));
        }
        if manifest.run_id != self.run_id || manifest.engine.precision != self.precision {
            return Err(Error::invalid(
                "manifest run ID or engine precision differs from the writer",
            ));
        }
        if !manifest.state.is_terminal() {
            return Err(Error::invalid("only a terminal run can be published"));
        }

        let Self {
            study,
            study_hash,
            destination,
            fields,
            events,
            series,
            mut staging,
            ..
        } = self;
        drop(events);
        drop(series);
        let complete = manifest.state == RunState::Completed;
        if let Some(fields) = fields {
            fields.finish(complete)?;
        }
        if manifest.state != RunState::Interrupted {
            CHECKPOINT.discard(staging.path())?;
        }

        manifest.resolved_study_sha256 = study_hash;
        manifest.artefacts = inventory::collect(staging.path(), true)?;
        check_study_hash(&manifest)?;
        let inputs = inventory::inputs(&manifest.artefacts);
        manifest
            .inputs
            .sort_unstable_by(|left, right| left.path.cmp(&right.path));
        if !manifest.inputs.is_empty() && manifest.inputs != inputs {
            return Err(Error::invalid(
                "manifest input inventory differs from archived files",
            ));
        }
        manifest.inputs = inputs;
        let field_bytes = manifest
            .artefacts
            .iter()
            .filter(|artefact| artefact.kind == ArtefactKind::Field)
            .try_fold(0_u64, |sum, artefact| {
                sum.checked_add(artefact.size_bytes.get())
            })
            .ok_or_else(|| Error::invalid("field artefact byte count overflow"))?;
        manifest.resources.field_bytes = SafeUint::new(field_bytes)?;
        manifest.validate()?;
        let mut fields = open_fields(staging.path(), &study, &manifest, None)?;
        let mut file = File::create_new(staging.path().join(MANIFEST))?;
        serde_json::to_writer_pretty(&mut file, &manifest)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        drop(file);
        sync_directory(staging.path())?;
        staging.publish(&destination)?;
        if let Some(fields) = &mut fields {
            fields.relocate(destination.join(FIELDS));
        }

        Ok(RunArchive {
            path: destination,
            manifest,
            study,
            fields,
        })
    }
}

/// A read-only archive whose manifest and file inventory have been verified.
#[derive(Debug)]
pub struct RunArchive {
    path: PathBuf,
    manifest: RunManifest,
    study: Arc<Study>,
    fields: Option<FieldReader>,
}

impl RunArchive {
    /// Opens a terminal run directory at its original or a copied location.
    pub fn open(path: &Path) -> Result<Self> {
        let path = published_directory(path)?;
        let manifest_path = path.join(MANIFEST);
        inventory::check_file_under(&path, &manifest_path)?;
        let manifest: RunManifest =
            serde_json::from_reader(BufReader::new(File::open(manifest_path)?))?;
        Self::verify(path, manifest, None)
    }

    /// Bounds manifest and field metadata reads, and lets the caller check the inventory
    /// before the archive reads any listed artefacts. Returns the exact manifest digest.
    pub fn open_checked(
        path: &Path,
        manifest_limit: u64,
        field_metadata_limit: u64,
        check_manifest: impl FnOnce(&RunManifest) -> Result<()>,
    ) -> Result<(Self, Sha256)> {
        let path = published_directory(path)?;
        let bytes = inventory::read_bounded_file(&path.join(MANIFEST), manifest_limit)?;
        let manifest = serde_json::from_slice(&bytes)?;
        check_manifest(&manifest)?;
        let digest = inventory::digest(&bytes);
        drop(bytes);
        Ok((
            Self::verify(path, manifest, Some(field_metadata_limit))?,
            digest,
        ))
    }

    fn verify(path: PathBuf, manifest: RunManifest, metadata_limit: Option<u64>) -> Result<Self> {
        manifest.validate()?;
        if !manifest.state.is_terminal() {
            return Err(Error::invalid(
                "archive manifest must record a terminal run",
            ));
        }
        if !manifest
            .artefacts
            .windows(2)
            .all(|pair| pair[0].path < pair[1].path)
        {
            return Err(Error::invalid("manifest artefacts must be ordered by path"));
        }
        let actual = inventory::collect(&path, false)?;
        inventory::verify(&manifest.artefacts, &actual)?;
        check_study_hash(&manifest)?;
        let checkpoint = CHECKPOINT.path();
        if manifest.state != RunState::Interrupted
            && actual.iter().any(|entry| entry.path.as_str() == checkpoint)
        {
            return Err(Error::invalid(
                "only interrupted runs can contain a checkpoint",
            ));
        }
        if manifest.inputs != inventory::inputs(&actual) {
            return Err(Error::invalid(
                "manifest input inventory differs from archived files",
            ));
        }

        let study: Study = verified::deserialize_study(&path, &manifest)?;
        study.validate()?;
        if manifest.engine.threads.get() != study.threads() {
            return Err(Error::invalid(
                "manifest worker count differs from the resolved study",
            ));
        }
        if manifest.model != study.model {
            return Err(Error::invalid(
                "manifest model differs from the resolved study",
            ));
        }
        if manifest.terrain_metadata != study.domain.terrain_metadata {
            return Err(Error::invalid(
                "manifest terrain_metadata differs from the resolved study",
            ));
        }
        let fields = open_fields(&path, &study, &manifest, metadata_limit)?;
        let archive = Self {
            path,
            manifest,
            study: Arc::new(study),
            fields,
        };
        archive.verify_events()?;
        archive.visit_series(|_| Ok(()))?;
        Ok(archive)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn manifest(&self) -> &RunManifest {
        &self.manifest
    }

    pub fn study(&self) -> &Study {
        &self.study
    }

    pub fn fields(&self) -> Option<&FieldReader> {
        self.fields.as_ref()
    }

    pub fn read_events<T: DeserializeOwned>(&self) -> Result<Vec<T>> {
        records::decode_events(&self.read_artefact(EVENTS)?)
    }

    pub fn read_series(&self) -> Result<Vec<SeriesSample>> {
        records::decode_series(&self.read_artefact(SERIES)?)
    }

    /// Reads the latest checkpoint, checking its current bytes against the manifest.
    pub fn read_checkpoint(&self) -> Result<Vec<u8>> {
        self.read_artefact(&CHECKPOINT.path())
    }

    /// Reads the diagnostic maxima payload, checking its current bytes against the manifest.
    pub fn read_maxima(&self) -> Result<Vec<u8>> {
        self.read_artefact(&MAXIMA.path())
    }

    pub fn read_input(&self, path: &RelativePath) -> Result<Vec<u8>> {
        if !inventory::under(path, INPUTS) {
            return Err(Error::invalid("input paths must start with inputs/"));
        }
        self.read_artefact(path.as_str())
    }

    fn read_artefact(&self, name: &str) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.copy_artefact(&RelativePath::new(name)?, &mut bytes)?;
        Ok(bytes)
    }
}

fn published_directory(path: &Path) -> Result<PathBuf> {
    let path = absolute_directory_path(path)?;
    inventory::check_directory(&path)?;
    let path = fs::canonicalize(path)?;
    Staging::check_published(&path)?;
    Ok(path)
}

fn absolute_directory_path(path: &Path) -> Result<PathBuf> {
    // Drop trailing separators so symlink_metadata checks the final entry itself.
    Ok(path::absolute(path)?.components().collect())
}

fn check_study_hash(manifest: &RunManifest) -> Result<()> {
    let study = manifest
        .artefacts
        .iter()
        .find(|artefact| artefact.path.as_str() == STUDY);
    if study.is_none_or(|artefact| artefact.sha256 != manifest.resolved_study_sha256) {
        return Err(Error::invalid(
            "resolved study digest differs from the manifest",
        ));
    }
    Ok(())
}

fn open_fields(
    path: &Path,
    study: &Study,
    manifest: &RunManifest,
    metadata_limit: Option<u64>,
) -> Result<Option<FieldReader>> {
    let root = path.join(FIELDS);
    let complete = manifest.state == RunState::Completed;
    match fs::symlink_metadata(&root) {
        Ok(_) => Ok(Some(FieldReader::open(
            &root,
            study,
            manifest.engine.precision,
            complete,
            &manifest.artefacts,
            metadata_limit,
        )?)),
        Err(error) if error.kind() == io::ErrorKind::NotFound && !complete => Ok(None),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err(Error::invalid(
            "a completed run requires all scheduled field frames",
        )),
        Err(error) => Err(error.into()),
    }
}
