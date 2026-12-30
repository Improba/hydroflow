//! Export the registered D1 initial studies used for the D5 CPU oracle.

use super::{StudyRun, basins, boundaries, cases, manning, regression};
use crate::{discover::Loaded, model::Case, output};
use hydroflow_model::hydraulic::HydraulicStudy;
use serde::Serialize;
use std::{fs, path::Path};

pub(crate) fn export(root: &Path, loaded: &[Loaded], directory: &Path) -> Result<(), String> {
    let mut files = fixed_studies(loaded)?
        .into_iter()
        .map(|(key, study)| study_json(key, study))
        .collect::<Result<Vec<_>, _>>()?;
    let [planar, radial] = basins::l02_oracle_inputs(root, ready_case(loaded, basins::L02)?)?;
    for (key, (study, times)) in [("l02-planar", planar), ("l02-radial", radial)] {
        files.push(study_json(key, study)?);
        files.push(json(format!("{key}-times.json"), &times)?);
    }

    fs::create_dir(directory).map_err(|error| {
        format!(
            "cannot create output directory {}: {error}",
            directory.display()
        )
    })?;
    let mut written = Vec::new();
    for (name, text) in &files {
        if let Err(error) = output::write(directory, name, text) {
            for name in written {
                let _ = fs::remove_file(directory.join(name));
            }
            let _ = fs::remove_dir(directory);
            return Err(error);
        }
        written.push(name);
    }
    Ok(())
}

fn fixed_studies(loaded: &[Loaded]) -> Result<Vec<(&'static str, HydraulicStudy)>, String> {
    let mut lake = case_studies(loaded, cases::LAKE_ISLAND)?;
    let lake = take_study(&mut lake, "square-64")?;
    let high_lake = raised_lake(lake.clone());
    let column = cases::column(ready_case(loaded, manning::A03)?)?;
    let uniform = ready_case(loaded, boundaries::UNIFORM)?;
    let strip = boundaries::Strip::new(uniform)?;
    let (_, mut dry) = regression::studies(ready_case(loaded, regression::R02)?)?;
    let mut fine = case_studies(loaded, cases::L01)?;
    Ok(vec![
        ("a02", lake),
        ("a03", column.study),
        (
            "a09-x",
            strip.study(uniform, boundaries::Direction::X).study,
        ),
        (
            "a09-y",
            strip.study(uniform, boundaries::Direction::Y).study,
        ),
        ("r02-x", take_study(&mut dry, "x-400")?),
        ("r02-y", take_study(&mut dry, "y-400")?),
        ("l01-stoker-x", take_study(&mut fine, "stoker-x-3200")?),
        ("l01-stoker-y", take_study(&mut fine, "stoker-y-3200")?),
        ("l01-ritter-x", take_study(&mut fine, "ritter-x-3200")?),
        ("l01-ritter-y", take_study(&mut fine, "ritter-y-3200")?),
        ("high-lake", high_lake),
    ])
}

fn raised_lake(mut study: HydraulicStudy) -> HydraulicStudy {
    for (bed, depth) in study.bed.iter_mut().zip(&mut study.h) {
        *bed = 500.0 + 0.01 * (*bed - 2.0);
        *depth = (500.0 - *bed).max(0.0);
    }
    study.qx.fill(0.0);
    study.qy.fill(0.0);
    study
}

fn ready_case<'a>(loaded: &'a [Loaded], id: &str) -> Result<&'a Case, String> {
    loaded
        .iter()
        .find(|entry| entry.case.id == id && entry.case.status == "ready")
        .map(|entry| &entry.case)
        .ok_or_else(|| format!("missing ready case {id}"))
}

fn case_studies(loaded: &[Loaded], id: &str) -> Result<Vec<StudyRun>, String> {
    cases::studies(ready_case(loaded, id)?)?.ok_or_else(|| format!("missing case studies for {id}"))
}

fn take_study(runs: &mut Vec<StudyRun>, label: &str) -> Result<HydraulicStudy, String> {
    let index = runs
        .iter()
        .position(|run| run.label == label)
        .ok_or_else(|| format!("missing study with label {label}"))?;
    Ok(runs.swap_remove(index).study)
}

fn study_json(key: &str, study: HydraulicStudy) -> Result<(String, String), String> {
    study
        .validate()
        .map_err(|error| format!("{key}: {error}"))?;
    json(format!("{key}.json"), &study)
}

fn json(name: String, payload: &impl Serialize) -> Result<(String, String), String> {
    let mut text = serde_json::to_string(payload).map_err(|error| format!("{name}: {error}"))?;
    text.push('\n');
    Ok((name, text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discover::discover;
    use hydroflow_model::hydraulic::Stop;

    #[test]
    fn exports_registered_geometry_and_high_lake_transform() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let loaded = discover(root).unwrap();
        let studies = fixed_studies(&loaded.cases).unwrap();
        let find = |name| &studies.iter().find(|(key, _)| *key == name).unwrap().1;
        assert_eq!(studies.len(), 11);
        assert_eq!(find("a02").stop, Stop::Steps(200));
        assert_eq!(find("a03").stop, Stop::Steps(500));
        assert!(find("a03").manning.is_some());
        for (key, nx, ny) in [
            ("a09-x", 50, 4),
            ("a09-y", 4, 50),
            ("r02-x", 400, 4),
            ("r02-y", 4, 400),
            ("l01-stoker-x", 3200, 4),
            ("l01-stoker-y", 4, 3200),
            ("l01-ritter-x", 3200, 4),
            ("l01-ritter-y", 4, 3200),
        ] {
            let study = find(key);
            assert_eq!((study.nx, study.ny), (nx, ny));
            if key.starts_with("a09") {
                assert!(study.boundaries.is_some());
                assert!(study.manning.is_some());
            } else {
                assert_eq!(study.stop, Stop::Time(6.0));
                assert_eq!(study.h.contains(&0.0), !key.starts_with("l01-stoker"));
            }
        }

        let original = find("a02");
        let raised = find("high-lake");
        assert_eq!(
            (raised.nx, raised.ny, raised.stop),
            (original.nx, original.ny, original.stop)
        );
        for i in 0..raised.bed.len() {
            assert_eq!(raised.bed[i], 500.0 + 0.01 * (original.bed[i] - 2.0));
            assert_eq!(raised.h[i], (500.0 - raised.bed[i]).max(0.0));
            assert_eq!((raised.qx[i], raised.qy[i]), (0.0, 0.0));
        }
    }
}
