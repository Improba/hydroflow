use crate::model::Case;

use super::{End, TraceRequirement};

/// The frozen schema describes metric sampling in prose. Bind explicitly to
/// the cases with all-step metrics and take typed setup values from those cases.
pub fn requirements(case: &Case) -> Result<Option<Vec<TraceRequirement>>, String> {
    let requirements = match case.id.as_str() {
        "a01-lac-au-repos-immerge"
        | "a02-lac-au-repos-ile"
        | "a03-conservation-volume"
        | "a04-symetries"
        | "l09-batiment-isole" => vec![requirement("domain", steps(case)?)],
        "a06-rupture-fond-sec-invariants" | "a10-mise-au-repos-invariants" => {
            let end = time(case, "final_time_s", None)?;
            directions(case)?
                .into_iter()
                .map(|direction| requirement(direction, end))
                .collect()
        }
        "a11-thacker-plan-invariants" => {
            vec![requirement("planar", time(case, "final_time_s", None)?)]
        }
        "l02-thacker-dix-periodes-invariants" => vec![
            // Caps frozen in the justifications of volume-drift-planar and
            // volume-drift-radial, respectively.
            requirement("planar", time(case, "planar_final_time_s", Some(45_035))?),
            requirement("radial", time(case, "radial_final_time_s", Some(4_503))?),
        ],
        "l04-pente-uniforme-rapports" => {
            let end = time(case, "final_time_s", None)?;
            let directions = directions(case)?;
            let mut required = Vec::new();
            for value in array(case, "step_ratios_r")? {
                let ratio = value
                    .as_float()
                    .filter(|value| value.is_finite() && *value > 0.0)
                    .ok_or_else(|| invalid(case, "step_ratios_r"))?;
                for direction in &directions {
                    required.push(requirement(format!("{direction}/ratio-{ratio}"), end));
                }
            }
            required
        }
        "l07-robustesse" => {
            let end = steps(case)?;
            (0..positive_integer(case, "draws")?)
                .map(|draw| requirement(format!("draw-{draw}"), end))
                .collect()
        }
        _ => return Ok(None),
    };
    Ok(Some(requirements))
}

fn requirement(label: impl Into<String>, end: End) -> TraceRequirement {
    TraceRequirement {
        label: label.into(),
        end,
    }
}

fn steps(case: &Case) -> Result<End, String> {
    Ok(End::Steps(positive_integer(case, "steps")?))
}

fn time(case: &Case, field: &str, max_steps: Option<u64>) -> Result<End, String> {
    let seconds = setup(case, field)?
        .as_float()
        .filter(|value| value.is_finite() && *value > 0.0)
        .ok_or_else(|| invalid(case, field))?;
    Ok(End::Time { seconds, max_steps })
}

fn directions(case: &Case) -> Result<Vec<&str>, String> {
    array(case, "directions")?
        .iter()
        .map(|value| {
            value
                .as_str()
                .filter(|direction| matches!(*direction, "x" | "y"))
                .ok_or_else(|| invalid(case, "directions"))
        })
        .collect()
}

fn positive_integer(case: &Case, field: &str) -> Result<u64, String> {
    setup(case, field)?
        .as_integer()
        .filter(|count| *count > 0)
        .map(|count| count as u64)
        .ok_or_else(|| invalid(case, field))
}

fn array<'a>(case: &'a Case, field: &str) -> Result<&'a [toml::Value], String> {
    setup(case, field)?
        .as_array()
        .filter(|values| !values.is_empty())
        .map(Vec::as_slice)
        .ok_or_else(|| invalid(case, field))
}

fn setup<'a>(case: &'a Case, field: &str) -> Result<&'a toml::Value, String> {
    case.setup
        .as_ref()
        .and_then(|setup| setup.get(field))
        .ok_or_else(|| invalid(case, field))
}

fn invalid(case: &Case, field: &str) -> String {
    format!(
        "{}: invalid or missing setup.{field} for trace coverage",
        case.id
    )
}
