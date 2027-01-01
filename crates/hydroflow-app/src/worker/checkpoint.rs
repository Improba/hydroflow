use hydroflow_engine::solver2d::{
    BoundaryBalance, Enriched, EnrichedState, FineState, Meeting, OpeningFlow, OpeningState,
    Restart,
};
use hydroflow_model::{
    contract::{Finite, Version1},
    hydraulic::HydraulicStudy,
    manifest::{EngineProvenance, RunId, RunManifest, RunState, Sha256},
};
use hydroflow_store::{ArchiveWriter, RunArchive};
use serde::{Deserialize, Deserializer, Serialize};

use super::{
    diagnostics::History,
    hydraulic::{DEADLINE_WARNING, SIGNAL_WARNING, field_values, notes, physics_warnings},
};
use crate::{Error, Result, hazard::HazardMaps};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Payload<H, V> {
    schema_version: Version1,
    run_id: RunId,
    resolved_study_sha256: Sha256,
    engine: EngineProvenance,
    frames: usize,
    step: u64,
    time: Finite,
    h: V,
    qx: V,
    qy: V,
    balance: Balance,
    /// Only for studies with local enrichment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    enriched: Option<Extra<V>>,
    /// Only for studies with the staggered scheme.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    faces: Option<[V; 2]>,
    /// Only for studies with structures.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    openings: Option<Openings<V>>,
    /// Only for studies with fine zones: depths then face speeds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fine: Option<[V; 2]>,
    history: H,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Extra<V> {
    vertical: V,
    reference: V,
    pressure: V,
    cells: Vec<u8>,
    corners: Vec<u8>,
    clock: Finite,
    phase: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Openings<V> {
    speeds: V,
    flows: Vec<Flow>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Flow {
    width_m: Finite,
    discharge_m3_s: Finite,
    volume_m3: Finite,
    peak_m3_s: Finite,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    peak_time_s: Option<Finite>,
}

impl Flow {
    fn new(flow: &OpeningFlow) -> Result<Self> {
        Ok(Self {
            width_m: Finite::new(flow.width_m)?,
            discharge_m3_s: Finite::new(flow.discharge_m3_s)?,
            volume_m3: Finite::new(flow.volume_m3)?,
            peak_m3_s: Finite::new(flow.peak_m3_s)?,
            peak_time_s: flow.peak_time_s.map(Finite::new).transpose()?,
        })
    }

    fn restore(self) -> OpeningFlow {
        OpeningFlow {
            width_m: self.width_m.get(),
            discharge_m3_s: self.discharge_m3_s.get(),
            volume_m3: self.volume_m3.get(),
            peak_m3_s: self.peak_m3_s.get(),
            peak_time_s: self.peak_time_s.map(Finite::get),
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Balance {
    inflow_m3: Finite,
    outflow_m3: Finite,
    backflow_m3: Finite,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    first_backflow_s: Option<Finite>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    first_approximate_outflow_s: Option<Finite>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    first_loose_level_s: Option<Finite>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    torrential_inflow_s: Option<[Finite; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    first_torrential_level_s: Option<Finite>,
    /// West, east, south and north. Omitted without any.
    #[serde(default, skip_serializing_if = "no_meeting")]
    first_meetings: [Option<SavedMeeting>; 4],
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedMeeting {
    time_s: Finite,
    parts: Option<[u32; 2]>,
    volumes_m3: [Finite; 2],
}

fn no_meeting(meetings: &[Option<SavedMeeting>; 4]) -> bool {
    meetings.iter().all(Option::is_none)
}

fn present<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<Finite>, D::Error> {
    Finite::deserialize(deserializer).map(Some)
}

/// JSON has no infinities or NaN, so check before writing plain numbers.
fn finite(values: &[f64]) -> Result<&[f64]> {
    for &value in values {
        Finite::new(value)?;
    }
    Ok(values)
}

fn values(values: Vec<Finite>) -> Vec<f64> {
    values.into_iter().map(Finite::get).collect()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn write(
    archive: &mut ArchiveWriter,
    manifest: &RunManifest,
    history: &History,
    frames: usize,
    step: u64,
    time: f64,
    state: [&[f64]; 3],
    balance: BoundaryBalance,
    extra: Enriched<'_>,
) -> Result<()> {
    let [h, qx, qy] = state.map(finite);
    let faces = extra.save_faces();
    let faces = match &faces {
        Some([u, v]) => Some([finite(u)?, finite(v)?]),
        None => None,
    };
    let openings = extra.save_openings();
    let openings = openings
        .as_ref()
        .map(|state| -> Result<Openings<_>> {
            Ok(Openings {
                speeds: finite(&state.speeds)?,
                flows: state.flows.iter().map(Flow::new).collect::<Result<_>>()?,
            })
        })
        .transpose()?;
    let fine = extra.save_fine();
    let fine = match &fine {
        Some(state) => Some([finite(&state.h)?, finite(&state.speeds)?]),
        None => None,
    };
    let enriched = extra.save();
    let enriched = enriched
        .as_ref()
        .map(|state| -> Result<Extra<_>> {
            Ok(Extra {
                vertical: finite(&state.vertical)?,
                reference: finite(&state.reference)?,
                pressure: finite(&state.pressure)?,
                cells: state.cells.clone(),
                corners: state.corners.clone(),
                clock: Finite::new(state.clock)?,
                phase: state.phase,
            })
        })
        .transpose()?;
    let payload = Payload {
        schema_version: Version1,
        run_id: manifest.run_id.clone(),
        resolved_study_sha256: manifest.resolved_study_sha256.clone(),
        engine: manifest.engine.clone(),
        frames,
        step,
        time: Finite::new(time)?,
        h: h?,
        qx: qx?,
        qy: qy?,
        balance: Balance {
            inflow_m3: Finite::new(balance.inflow_m3)?,
            outflow_m3: Finite::new(balance.outflow_m3)?,
            backflow_m3: Finite::new(balance.backflow_m3)?,
            first_backflow_s: balance.first_backflow_s.map(Finite::new).transpose()?,
            first_approximate_outflow_s: balance
                .first_approximate_outflow_s
                .map(Finite::new)
                .transpose()?,
            first_loose_level_s: balance.first_loose_level_s.map(Finite::new).transpose()?,
            torrential_inflow_s: match balance.torrential_inflow_s {
                Some([first, last]) => Some([Finite::new(first)?, Finite::new(last)?]),
                None => None,
            },
            first_torrential_level_s: (balance.first_torrential_level_s)
                .map(Finite::new)
                .transpose()?,
            first_meetings: save_meetings(balance.first_meetings)?,
        },
        enriched,
        faces,
        openings,
        fine,
        history,
    };
    Ok(archive.write_checkpoint_with(|output| Ok(serde_json::to_writer(output, &payload)?))?)
}

fn save_meetings(meetings: [Option<Meeting>; 4]) -> Result<[Option<SavedMeeting>; 4]> {
    let mut saved = [const { None }; 4];
    for (saved, meeting) in saved.iter_mut().zip(meetings) {
        if let Some(meeting) = meeting {
            let [entered, left] = meeting.volumes_m3;
            *saved = Some(SavedMeeting {
                time_s: Finite::new(meeting.time_s)?,
                parts: meeting.parts,
                volumes_m3: [Finite::new(entered)?, Finite::new(left)?],
            });
        }
    }
    Ok(saved)
}

pub(super) struct Resume {
    pub(super) restart: Restart,
    pub(super) history: History,
    pub(super) frames: usize,
    pub(super) hazard: Option<HazardMaps>,
}

pub(super) fn load(
    parent: &RunArchive,
    engine: &EngineProvenance,
    hydraulic: &HydraulicStudy,
) -> Result<Resume> {
    let manifest = parent.manifest();
    if manifest.state != RunState::Interrupted {
        return Err(Error::invalid(
            "only an interrupted hydraulic run can be resumed",
        ));
    }
    if &manifest.engine != engine {
        return Err(Error::invalid(
            "resume requires the original engine build, machine and settings",
        ));
    }
    // The archive verifies the payload size and digest against the manifest
    // before decoding. The identity inside the payload binds it to this run.
    let payload: Payload<History, Vec<Finite>> = serde_json::from_slice(&parent.read_checkpoint()?)
        .map_err(|error| Error::invalid(format!("invalid hydraulic checkpoint: {error}")))?;
    if payload.run_id != manifest.run_id
        || payload.resolved_study_sha256 != manifest.resolved_study_sha256
        || payload.engine != manifest.engine
    {
        return Err(Error::invalid(
            "checkpoint identity differs from the parent manifest",
        ));
    }
    let balance = payload.balance;
    let restart = Restart {
        step: payload.step,
        time: payload.time.get(),
        h: values(payload.h),
        qx: values(payload.qx),
        qy: values(payload.qy),
        balance: BoundaryBalance {
            inflow_m3: balance.inflow_m3.get(),
            outflow_m3: balance.outflow_m3.get(),
            backflow_m3: balance.backflow_m3.get(),
            first_backflow_s: balance.first_backflow_s.map(Finite::get),
            first_approximate_outflow_s: balance.first_approximate_outflow_s.map(Finite::get),
            first_loose_level_s: balance.first_loose_level_s.map(Finite::get),
            torrential_inflow_s: balance
                .torrential_inflow_s
                .map(|span| span.map(Finite::get)),
            first_torrential_level_s: balance.first_torrential_level_s.map(Finite::get),
            first_meetings: balance.first_meetings.map(|meeting| {
                meeting.map(|saved| Meeting {
                    time_s: saved.time_s.get(),
                    parts: saved.parts,
                    volumes_m3: saved.volumes_m3.map(Finite::get),
                })
            }),
        },
        enriched: payload.enriched.map(|extra| EnrichedState {
            vertical: values(extra.vertical),
            reference: values(extra.reference),
            pressure: values(extra.pressure),
            cells: extra.cells,
            corners: extra.corners,
            clock: extra.clock.get(),
            phase: extra.phase,
        }),
        faces: payload.faces.map(|faces| faces.map(values)),
        openings: payload.openings.map(|state| OpeningState {
            speeds: values(state.speeds),
            flows: state.flows.into_iter().map(Flow::restore).collect(),
        }),
        fine: payload.fine.map(|[h, speeds]| FineState {
            h: values(h),
            speeds: values(speeds),
        }),
    };
    let study = parent.study();
    let period_s = study.period_s();
    restart
        .validate(hydraulic, Some(period_s))
        .map_err(Error::invalid)?;
    let history = payload.history;
    history.validate_restore(hydraulic, &restart)?;
    history.validate_fine(study, hydraulic, restart.fine.as_ref())?;
    let summary = history.summary()?;
    if serde_json::to_vec(&manifest.diagnostics)? != serde_json::to_vec(&summary)?
        || parent.read_maxima()? != history.maxima(hydraulic)?
    {
        return Err(Error::invalid(
            "checkpoint diagnostics differ from the parent archive",
        ));
    }
    let (_, refinement) = study.refined_study()?;
    let notes = notes(study, hydraulic, refinement.as_ref())?;
    let physics = physics_warnings(restart.balance).map(|(_, warning)| warning);
    let known: Vec<_> = notes.into_iter().chain(physics).collect();
    let mut warnings = manifest.warnings.iter().map(|warning| warning.as_str());
    if !warnings
        .by_ref()
        .take(known.len())
        .eq(known.iter().map(String::as_str))
        || !matches!(warnings.next(), Some(DEADLINE_WARNING | SIGNAL_WARNING))
        || warnings.next().is_some()
    {
        return Err(Error::invalid(
            "checkpoint warnings differ from the parent manifest",
        ));
    }
    let frames = payload.frames;
    let last_tick = restart.time as u32 / period_s * period_s;
    let expected_frames = (last_tick / period_s) as usize + 1;
    let reader = parent
        .fields()
        .ok_or_else(|| Error::invalid("checkpoint requires archived fields"))?;
    if frames != expected_frames || reader.frame_count() != frames {
        return Err(Error::invalid(
            "checkpoint output cursor differs from the archived field prefix",
        ));
    }
    if restart.time == f64::from(last_tick) {
        for (field, expected) in
            field_values(study, hydraulic, [&restart.h, &restart.qx, &restart.qy])
        {
            let actual = reader.read_frame(field, frames - 1)?;
            if !actual
                .into_iter()
                .map(f64::to_bits)
                .eq(expected.into_iter().map(f64::to_bits))
            {
                return Err(Error::invalid(
                    "checkpoint state differs from the last archived field frame",
                ));
            }
        }
    }
    history.validate_series_prefix(period_s, frames, &parent.read_series()?)?;
    let hazard = if study.outputs.hazard.is_some() {
        let maps = HazardMaps::read(&parent.read_hazard()?, study, hydraulic)?;
        maps.validate_restore(&restart)?;
        Some(maps)
    } else {
        None
    };
    Ok(Resume {
        restart,
        history,
        frames,
        hazard,
    })
}
