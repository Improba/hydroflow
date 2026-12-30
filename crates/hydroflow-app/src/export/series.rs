use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};

use hydroflow_model::{
    coordinates::{PixelRegistration, RowOrder, VerticalDatum},
    manifest::{RunId, RunState},
    study::{FieldDimensions, FieldName, FieldUnit, Model, StudyPoint},
};
use hydroflow_store::RunArchive;

use super::{ExportKind, ExportLabel, result_quality};
use crate::{Error, Result};

mod section;

const HEADER: &str = concat!(
    "run_id,run_state,result_quality,model,start_time_utc,projected_crs,vertical_datum,",
    "pixel_registration,row_order,stored_frames,scheduled_frames,elapsed_s,",
    "source,id,quantity,unit,value,applicability,easting_m,northing_m,",
    "end_easting_m,end_northing_m\r\n"
);

pub(super) fn read_label(file: impl Read) -> Result<ExportLabel> {
    let mut reader = BufReader::new(file.take(1024));
    let mut line = String::new();
    reader.read_line(&mut line)?;
    if line != HEADER {
        return Err(Error::invalid("export table has an invalid header"));
    }
    line.clear();
    reader.read_line(&mut line)?;
    let mut columns = line.split(',');
    let invalid = || Error::invalid("export table has no leading metadata row");
    let (Some(id), Some(state), Some(quality)) = (columns.next(), columns.next(), columns.next())
    else {
        return Err(invalid());
    };
    if columns.nth(9) != Some("run") {
        return Err(invalid());
    }
    Ok(ExportLabel {
        run_id: RunId::new(id)?,
        state: serde_json::from_value(state.into())?,
        quality: serde_json::from_value(quality.into())?,
        kind: ExportKind::Series,
    })
}

pub(super) fn write(archive: &RunArchive, output: impl Write) -> Result<()> {
    let study = archive.study();
    let run = archive.manifest();
    let fields = archive.fields();
    let prefix = format!(
        "{},{},{},{},{},EPSG:{},{},{},{},{},{}",
        run.run_id.as_str(),
        match run.state {
            RunState::Queued => "queued",
            RunState::Running => "running",
            RunState::Completed => "completed",
            RunState::Failed => "failed",
            RunState::Cancelled => "cancelled",
            RunState::Interrupted => "interrupted",
        },
        result_quality(run).as_str(),
        match run.model {
            Model::Dummy => "dummy",
            Model::Swe2d => "swe_2d",
        },
        study.conditions.start_time_utc.as_str(),
        study.domain.projected_crs.epsg.get(),
        match study.domain.vertical_datum {
            VerticalDatum::Unknown => "unknown".to_owned(),
            VerticalDatum::Epsg(code) => format!("EPSG:{}", code.get()),
        },
        match study.domain.grid.pixel_registration {
            PixelRegistration::CellCorner => "cell_corner",
            PixelRegistration::CellCentre => "cell_centre",
        },
        match study.domain.grid.row_order {
            RowOrder::NorthToSouth => "north_to_south",
            RowOrder::SouthToNorth => "south_to_north",
        },
        fields.map_or(0, |reader| reader.frame_count()),
        study.step_count() / study.outputs.every_steps.get() + 1,
    );
    let mut table = Table {
        prefix,
        output: BufWriter::new(output),
    };
    table.output.write_all(HEADER.as_bytes())?;
    table.row(None, "run", "", "", "", None, "metadata", &[])?;
    archive.visit_series(|sample| {
        table.row(
            Some(sample.elapsed_s),
            "diagnostic",
            "",
            &sample.name,
            diagnostic_unit(&sample.name),
            Some(sample.value.get()),
            "stored",
            &[],
        )
    })?;
    if fields.is_some() && (!study.domain.probes.is_empty() || !study.domain.sections.is_empty()) {
        geometry(archive, &mut table)?;
    }
    table.output.flush()?;
    Ok(())
}

fn geometry(archive: &RunArchive, table: &mut Table<impl Write>) -> Result<()> {
    let study = archive.study();
    let grid = &study.domain.grid;
    let locations = study
        .domain
        .probes
        .iter()
        .map(|probe| {
            let (row, column) = grid
                .cell_at(probe.point)
                .ok_or_else(|| Error::invalid("probe falls outside the verified grid"))?;
            Ok(row as usize * grid.columns.get() as usize + column as usize)
        })
        .collect::<Result<Vec<_>>>()?;
    let have = |name| study.outputs.fields.iter().any(|field| field.name == name);
    let discharge_possible = study.model == Model::Swe2d
        && [
            FieldName::Depth,
            FieldName::VelocityEast,
            FieldName::VelocityNorth,
        ]
        .into_iter()
        .all(have);
    let sections = if discharge_possible {
        study
            .domain
            .sections
            .iter()
            .map(|section| section::Sampling::new(grid, section))
            .collect::<Result<Vec<_>>>()?
    } else {
        Vec::new()
    };
    let needed = |dimensions: &FieldDimensions| {
        matches!(dimensions, FieldDimensions::HorizontalGrid { .. })
            && (!locations.is_empty() || !sections.is_empty())
    };
    let reader = archive
        .fields()
        .expect("geometry sampling requires stored fields");
    for index in 0..reader.frame_count() {
        let elapsed_s = reader.elapsed_s(index);
        let mut frame = Vec::new();
        for field in &study.outputs.fields {
            if needed(&field.dimensions) {
                frame.push((field.name, reader.read_frame(field.name, index)?));
            }
        }
        let values = |name| {
            frame
                .iter()
                .find_map(|(field, values)| (*field == name).then_some(values.as_slice()))
        };
        let east = values(FieldName::VelocityEast);
        let north = values(FieldName::VelocityNorth);
        for (probe, &cell) in study.domain.probes.iter().zip(&locations) {
            for (name, values) in &frame {
                table.row(
                    elapsed_s,
                    "probe",
                    probe.id.as_str(),
                    quantity(*name),
                    unit(name.unit()),
                    Some(values[cell]),
                    "containing_cell",
                    &[probe.point],
                )?;
            }
            if let (Some(east), Some(north)) = (east, north) {
                let speed = east[cell].hypot(north[cell]);
                let value = speed.is_finite().then_some(speed);
                table.row(
                    elapsed_s,
                    "probe",
                    probe.id.as_str(),
                    "speed",
                    "m/s",
                    value,
                    if value.is_some() {
                        "containing_cell"
                    } else {
                        "unrepresentable"
                    },
                    &[probe.point],
                )?;
            }
            if frame.is_empty() {
                table.row(
                    elapsed_s,
                    "probe",
                    probe.id.as_str(),
                    "",
                    "",
                    None,
                    "no_grid_fields",
                    &[probe.point],
                )?;
            }
        }
        for (section_index, section) in study.domain.sections.iter().enumerate() {
            let (value, applicability) = match (
                sections.get(section_index),
                values(FieldName::Depth),
                east,
                north,
            ) {
                (Some(sampling), Some(depth), Some(east), Some(north)) => {
                    let discharge = sampling.discharge(depth, east, north);
                    let value = discharge.is_finite().then_some(discharge);
                    (
                        value,
                        if value.is_some() {
                            "left_normal_cell_integral"
                        } else {
                            "unrepresentable"
                        },
                    )
                }
                _ if study.model == Model::Dummy => (None, "unsupported_model"),
                _ => (None, "missing_fields"),
            };
            table.row(
                elapsed_s,
                "section",
                section.id.as_str(),
                "discharge",
                "m3/s",
                value,
                applicability,
                &[section.start, section.end],
            )?;
        }
    }
    Ok(())
}

struct Table<W> {
    prefix: String,
    output: W,
}

impl<W: Write> Table<W> {
    #[allow(clippy::too_many_arguments)]
    fn row(
        &mut self,
        elapsed_s: Option<u32>,
        source: &str,
        id: &str,
        quantity: &str,
        unit: &str,
        value: Option<f64>,
        applicability: &str,
        coordinates: &[StudyPoint],
    ) -> io::Result<()> {
        write!(
            self.output,
            "{},{},{},{},{},{},{},{}",
            self.prefix,
            elapsed_s.map_or_else(String::new, |time| time.to_string()),
            source,
            csv_label(id),
            quantity,
            unit,
            value.map_or_else(String::new, |value| value.to_string()),
            applicability
        )?;
        for point in coordinates {
            write!(
                self.output,
                ",{},{}",
                point.easting_m.get(),
                point.northing_m.get()
            )?;
        }
        for _ in coordinates.len()..2 {
            self.output.write_all(b",,")?;
        }
        self.output.write_all(b"\r\n")
    }
}

fn csv_label(id: &str) -> String {
    if id.is_empty() {
        return String::new();
    }
    let head = id.trim_start_matches(|ch: char| ch.is_whitespace() || ch.is_control());
    let prefix = if head.starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠', '\'']) {
        "'"
    } else {
        ""
    };
    format!("\"{prefix}{}\"", id.replace('"', "\"\""))
}

fn quantity(name: FieldName) -> &'static str {
    match name {
        FieldName::DummySignal => "dummy_signal",
        FieldName::DummyEastComponent => "dummy_east_component",
        FieldName::DummyNorthComponent => "dummy_north_component",
        FieldName::Depth => "depth",
        FieldName::VelocityEast => "velocity_east",
        FieldName::VelocityNorth => "velocity_north",
    }
}

fn unit(unit: FieldUnit) -> &'static str {
    match unit {
        FieldUnit::Dimensionless => "1",
        FieldUnit::Metres => "m",
        FieldUnit::MetresPerSecond => "m/s",
    }
}

fn diagnostic_unit(quantity: &str) -> &'static str {
    if quantity.ends_with("_m3") {
        "m3"
    } else if matches!(quantity, "min_dt_s" | "median_dt_s") {
        "s"
    } else if quantity == "min_depth_m" {
        "m"
    } else if quantity.starts_with("dummy_east_component_")
        || quantity.starts_with("dummy_north_component_")
    {
        "m/s"
    } else if quantity.starts_with("dummy_signal_")
        || matches!(
            quantity,
            "step_count"
                | "max_residual_step"
                | "relative_residual"
                | "affected_volume_fraction"
                | "max_affected_volume_fraction"
        )
    {
        "1"
    } else {
        ""
    }
}
