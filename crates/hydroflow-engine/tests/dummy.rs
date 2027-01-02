use std::{cell::Cell, convert::Infallible};

use hydroflow_engine::{
    Real, RunError, SyntheticEvent, SyntheticOutcome, SyntheticStep, run_dummy,
};
use hydroflow_model::{
    contract::{Count, Finite, Index, Label, Positive, Timestamp, Version1},
    coordinates::{EpsgCode, PixelRegistration, ProjectedCrs, RowOrder, VerticalDatum},
    study::{
        AxisOrder, BoundaryCondition, BoundarySegment, Conditions, Domain, DummyWarning, Edge,
        FieldDimensions, FieldName, Grid, MissingData, Model, Numerics, OriginCorner, OutputField,
        Outputs, Study, Terrain, VerticalSampling,
    },
};

fn dummy() -> Study {
    Study {
        schema_version: Version1,
        name: Label::new("Synthetic dummy test").unwrap(),
        model: Model::Dummy,
        domain: Domain {
            projected_crs: ProjectedCrs {
                epsg: EpsgCode::new(2154).unwrap(),
            },
            vertical_datum: VerticalDatum::Epsg(EpsgCode::new(5720).unwrap()),
            grid: Grid {
                columns: Count::new(3).unwrap(),
                rows: Count::new(2).unwrap(),
                origin_easting_m: Finite::new(700_000.0).unwrap(),
                origin_northing_m: Finite::new(6_600_000.0).unwrap(),
                origin_corner: OriginCorner::NorthWest,
                pixel_registration: PixelRegistration::CellCorner,
                axis_order: AxisOrder::EastingNorthing,
                row_order: RowOrder::NorthToSouth,
                cell_width_m: Positive::new(2.5).unwrap(),
                cell_height_m: Positive::new(2.5).unwrap(),
                missing_data: MissingData::Reject,
            },
            terrain: Terrain::SyntheticFlat {
                elevation_m: Finite::new(120.0).unwrap(),
            },
            terrain_metadata: None,
            exclusion_mask: None,
            probes: Vec::new(),
            sections: Vec::new(),
            structures: Vec::new(),
            refinement: None,
        },
        conditions: Conditions {
            initial: None,
            start_time_utc: Timestamp::new("2026-01-01T00:00:00Z").unwrap(),
            duration_s: Count::new(12).unwrap(),
            boundaries: [
                (Edge::North, 3),
                (Edge::East, 2),
                (Edge::South, 3),
                (Edge::West, 2),
            ]
            .into_iter()
            .map(|(edge, length)| BoundarySegment {
                edge,
                start_index: Index::new(0).unwrap(),
                end_index_exclusive: Count::new(length).unwrap(),
                condition: BoundaryCondition::Wall {},
            })
            .collect(),
        },
        numerics: Numerics::Dummy {
            time_step_s: Count::new(3).unwrap(),
            warning: DummyWarning::AtStep {
                step: Count::new(2).unwrap(),
            },
        },
        outputs: Outputs {
            every_steps: Count::new(2).unwrap(),
            fields: [
                (
                    FieldName::DummySignal,
                    FieldDimensions::HorizontalGrid {
                        vertical: VerticalSampling::Surface {},
                    },
                ),
                (FieldName::DummyEastComponent, FieldDimensions::Scalar {}),
                (
                    FieldName::DummyNorthComponent,
                    FieldDimensions::HorizontalGrid {
                        vertical: VerticalSampling::Elevation {
                            elevation_m: Finite::new(120.0).unwrap(),
                        },
                    },
                ),
            ]
            .into_iter()
            .map(|(name, dimensions)| OutputField {
                name,
                unit: name.unit(),
                dimensions,
            })
            .collect(),
            hazard: None,
        },
    }
}

fn step(step: u32) -> SyntheticStep {
    SyntheticStep {
        step,
        total_steps: 4,
        elapsed_s: step * 3,
    }
}

#[test]
fn emits_scheduled_fields_and_diagnostics_with_reused_buffers() {
    let study = dummy();
    let mut buffer_pointers = Vec::new();
    let mut events = Vec::new();
    let outcome = run_dummy(
        &study,
        |event| {
            match event {
                SyntheticEvent::Frame(frame) => {
                    let count = frame.step.step;
                    events.push(("frame", count));
                    assert_eq!(frame.step, step(count));
                    let expected: [&[Real]; 3] = match count {
                        0 => [
                            &[31., 32., 33., 34., 35., 36.],
                            &[40.],
                            &[83., 84., 85., 86., 87., 88.],
                        ],
                        2 => [
                            &[37., 38., 39., 40., 41., 42.],
                            &[46.],
                            &[89., 90., 91., 92., 93., 94.],
                        ],
                        4 => [
                            &[43., 44., 45., 46., 47., 48.],
                            &[52.],
                            &[95., 96., 97., 98., 99., 100.],
                        ],
                        _ => panic!("unscheduled frame at {count}"),
                    };
                    assert_eq!(frame.fields().len(), expected.len());
                    for (index, (definition, values)) in frame.fields().enumerate() {
                        assert_eq!(definition, &study.outputs.fields[index]);
                        assert_eq!(values, expected[index]);
                        if count == 0 {
                            buffer_pointers.push(values.as_ptr());
                        } else {
                            assert_eq!(values.as_ptr(), buffer_pointers[index]);
                        }
                    }
                }
                SyntheticEvent::Progress(progress) => {
                    let count = progress.step.step;
                    events.push(("progress", count));
                    assert_eq!(progress.step, step(count));
                    let diagnostics: Vec<_> = progress
                        .diagnostics()
                        .map(|values| (values.name, values.min, values.max))
                        .collect();
                    let elapsed = Real::from(progress.step.elapsed_s);
                    assert_eq!(
                        diagnostics,
                        [
                            (FieldName::DummySignal, 31. + elapsed, 36. + elapsed),
                            (FieldName::DummyEastComponent, 40. + elapsed, 40. + elapsed),
                            (FieldName::DummyNorthComponent, 83. + elapsed, 88. + elapsed),
                        ]
                    );
                }
                SyntheticEvent::Warning(warning) => {
                    events.push(("warning", warning.step));
                    assert_eq!(warning, step(2));
                }
            }
            Ok::<(), Infallible>(())
        },
        || false,
    )
    .unwrap();

    assert_eq!(outcome, SyntheticOutcome::Completed(step(4)));
    assert_eq!(
        events,
        [
            ("frame", 0),
            ("progress", 1),
            ("progress", 2),
            ("warning", 2),
            ("frame", 2),
            ("progress", 3),
            ("progress", 4),
            ("frame", 4),
        ]
    );
}

fn field_bytes(study: &Study) -> Vec<u8> {
    let mut bytes = Vec::new();
    run_dummy(
        study,
        |event| {
            if let SyntheticEvent::Frame(frame) = event {
                for (_, values) in frame.fields() {
                    bytes.extend(values.iter().flat_map(|value| value.to_le_bytes()));
                }
            }
            Ok::<(), Infallible>(())
        },
        || false,
    )
    .unwrap();
    bytes
}

#[test]
fn field_bytes_replay_exactly_and_respond_to_terrain_elevation() {
    let mut study = dummy();
    let bytes = field_bytes(&study);
    assert_eq!(bytes.len(), 3 * (6 + 1 + 6) * size_of::<Real>());
    assert_eq!(bytes, field_bytes(&study));

    study.domain.terrain = Terrain::SyntheticFlat {
        elevation_m: Finite::new(124.0).unwrap(),
    };
    let changed = field_bytes(&study);
    for (original, changed) in bytes.chunks_exact(8).zip(changed.chunks_exact(8)) {
        let original = Real::from_le_bytes(original.try_into().unwrap());
        let changed = Real::from_le_bytes(changed.try_into().unwrap());
        assert_eq!(changed - original, 1.0);
    }
}

#[test]
fn extreme_finite_elevations_produce_finite_values() {
    let mut study = dummy();
    for elevation in [Real::MAX, Real::MIN] {
        let elevation_m = Finite::new(elevation).unwrap();
        study.domain.terrain = Terrain::SyntheticFlat { elevation_m };
        study.outputs.fields[2].dimensions = FieldDimensions::HorizontalGrid {
            vertical: VerticalSampling::Elevation { elevation_m },
        };
        let bytes = field_bytes(&study);
        assert!(
            bytes
                .chunks_exact(8)
                .all(|value| { Real::from_le_bytes(value.try_into().unwrap()).is_finite() })
        );
    }
}

#[test]
fn cancellation_stops_only_at_boundaries_and_keeps_due_events() {
    for (requested, expected_frames, expected_warnings) in [
        (0, vec![0], vec![]),
        (1, vec![0], vec![]),
        (2, vec![0, 2], vec![2]),
        (4, vec![0, 2, 4], vec![2]),
    ] {
        let latest = Cell::new(0);
        let mut progress = Vec::new();
        let mut frames = Vec::new();
        let mut warnings = Vec::new();
        let outcome = run_dummy(
            &dummy(),
            |event| {
                match event {
                    SyntheticEvent::Frame(frame) => frames.push(frame.step.step),
                    SyntheticEvent::Progress(report) => {
                        latest.set(report.step.step);
                        progress.push(report.step.step);
                    }
                    SyntheticEvent::Warning(warning) => warnings.push(warning.step),
                }
                Ok::<(), Infallible>(())
            },
            || latest.get() == requested,
        )
        .unwrap();

        let expected = if requested == 4 {
            SyntheticOutcome::Completed(step(4))
        } else {
            SyntheticOutcome::Cancelled(step(requested))
        };
        assert_eq!(outcome, expected);
        assert_eq!(progress, (1..=requested).collect::<Vec<_>>());
        assert_eq!(frames, expected_frames);
        assert_eq!(warnings, expected_warnings);
    }
}

#[test]
fn disabled_warning_stays_silent_and_depth_average_uses_the_declared_order() {
    let mut study = dummy();
    let Numerics::Dummy { warning, .. } = &mut study.numerics else {
        unreachable!();
    };
    *warning = DummyWarning::Disabled {};
    study.outputs.fields[0].dimensions = FieldDimensions::HorizontalGrid {
        vertical: VerticalSampling::DepthAverage {},
    };
    study.outputs.fields.swap(0, 2);
    run_dummy(
        &study,
        |event| {
            assert!(!matches!(event, SyntheticEvent::Warning(_)));
            if let SyntheticEvent::Frame(frame) = event {
                let (definition, values) = frame.fields().last().unwrap();
                assert_eq!(definition.name, FieldName::DummySignal);
                let first = 32.0 + Real::from(frame.step.elapsed_s);
                assert_eq!(
                    values,
                    &[
                        first,
                        first + 1.,
                        first + 2.,
                        first + 3.,
                        first + 4.,
                        first + 5.
                    ]
                );
            }
            Ok::<(), Infallible>(())
        },
        || false,
    )
    .unwrap();
}

#[test]
fn rejects_invalid_studies_before_observing_callbacks() {
    let mut study = dummy();
    study.outputs.fields.clear();
    let result = run_dummy::<Infallible>(
        &study,
        |_| panic!("invalid study emitted synthetic output"),
        || panic!("invalid study queried cancellation"),
    );
    let Err(RunError::InvalidStudy(error)) = result else {
        panic!("invalid study accepted");
    };
    assert!(error.to_string().contains("outputs.fields"));
}

#[test]
fn stops_immediately_when_the_frame_consumer_fails() {
    let storage_failure = "synthetic storage test failure";
    let mut failed = false;
    let result = run_dummy(
        &dummy(),
        |event| {
            assert!(!failed);
            if let SyntheticEvent::Frame(frame) = event
                && frame.step.step == 2
            {
                failed = true;
                return Err(storage_failure);
            }
            Ok(())
        },
        || false,
    );
    assert!(failed);
    assert!(matches!(result, Err(RunError::Consumer(error)) if error == storage_failure));
}
