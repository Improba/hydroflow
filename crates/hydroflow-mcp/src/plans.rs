//! Single-use approval state within one MCP host.
use std::{
    collections::BTreeMap,
    io,
    time::{Duration, Instant},
};

use hydroflow_app::{
    Application, Error, LaunchPolicy, Result, decode_json,
    model::manifest::Sha256,
    operations::{Operation, launch_with_verified_digest},
};
use rmcp::model::{CallToolResult, JsonObject};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};
use sha2::{Digest, Sha256 as Hasher};

use crate::limits;

const LIFETIME: Duration = Duration::from_secs(5 * 60);
const CAPACITY: usize = 32;
const UNAVAILABLE: &str = "Unknown, expired or used execution plan. Create a new plan.";
const STALE: &str = "Execution plan is stale. Create a new plan.";

pub(crate) const OPERATIONS: [Operation; 6] = [
    Operation::Launch,
    Operation::Resume,
    Operation::CampaignLaunch,
    Operation::ImportTerrain,
    Operation::ExportSeries,
    Operation::Cancel,
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlanInput {
    tool: String,
    arguments: JsonObject,
    #[serde(default, deserialize_with = "present_object")]
    baseline: Option<JsonObject>,
}

fn present_object<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<JsonObject>, D::Error> {
    JsonObject::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExecutionInput {
    plan_id: String,
    arguments: JsonObject,
}

#[derive(Default)]
pub(crate) struct Plans {
    entries: BTreeMap<String, Plan>,
}

struct Plan {
    expires: Instant,
    operation: Operation,
    arguments: [u8; 32],
    preview: [u8; 32],
}

impl Plans {
    pub(crate) fn create(&mut self, app: &Application, bytes: &[u8]) -> Result<CallToolResult> {
        let input: PlanInput = decode_json(bytes)?;
        let operation = OPERATIONS
            .into_iter()
            .find(|operation| operation.name() == input.tool)
            .ok_or_else(|| Error::invalid("Choose a tool that requires an execution plan."))?;
        if input.baseline.is_some() && operation != Operation::Launch {
            return Err(Error::invalid(
                "Only a launch plan accepts a baseline study.",
            ));
        }
        self.expire(Instant::now());
        if self.entries.len() >= CAPACITY {
            return Err(Error::Conflict(
                "Execution plan capacity is in use. Execute a plan or wait for one to expire."
                    .into(),
            ));
        }
        let bytes = arguments_bytes(input.arguments)?;
        let baseline = input.baseline.map(arguments_bytes).transpose()?;
        let preview = operation.preview(app, &bytes, baseline.as_deref())?;
        let id = random_id()?;
        if self.entries.contains_key(&id) {
            return Err(Error::Conflict("Create a new execution plan.".into()));
        }
        let plan = Plan {
            expires: Instant::now() + LIFETIME,
            operation,
            arguments: Hasher::digest(&bytes).into(),
            preview: preview_digest(operation, &preview)?,
        };
        let response = limits::structured(json!({"plan_id": id, "preview": preview}))?;
        self.entries.insert(id, plan);
        Ok(response)
    }

    pub(crate) fn execute(
        &mut self,
        app: &Application,
        operation: Operation,
        bytes: &[u8],
    ) -> Result<CallToolResult> {
        let input: ExecutionInput = decode_json(bytes).map_err(|why| {
            Error::invalid(format!(
                "Send plan_id and arguments from a matching execution plan. {why}"
            ))
        })?;
        let bytes = arguments_bytes(input.arguments)?;
        let plan = self.take(&input.plan_id, operation, &bytes, Instant::now())?;
        let preview = operation
            .preview(app, &bytes, None)
            .map_err(|_| Error::Conflict(STALE.into()))?;
        plan.check(&preview, Instant::now())?;
        let value = if operation == Operation::Launch {
            let digest = preview["source"]["resolved_study_sha256"]
                .as_str()
                .ok_or_else(|| io::Error::other("launch preview has no resolved study digest"))?;
            launch_with_verified_digest(app, &bytes, &Sha256::new(digest)?, LaunchPolicy::Reuse)?
        } else {
            operation.invoke(app, &bytes, LaunchPolicy::Reuse)?
        };
        limits::structured(value)
    }

    fn take(&mut self, id: &str, operation: Operation, bytes: &[u8], now: Instant) -> Result<Plan> {
        self.expire(now);
        let plan = self
            .entries
            .get(id)
            .ok_or_else(|| Error::Conflict(UNAVAILABLE.into()))?;
        let arguments: [u8; 32] = Hasher::digest(bytes).into();
        if operation != plan.operation || arguments != plan.arguments {
            return Err(Error::Conflict(
                "Execution plan does not match the requested tool and arguments.".into(),
            ));
        }
        Ok(self
            .entries
            .remove(id)
            .expect("looked up the plan under the same lock"))
    }

    fn expire(&mut self, now: Instant) {
        self.entries.retain(|_, plan| plan.expires > now);
    }
}

impl Plan {
    fn check(&self, preview: &Value, now: Instant) -> Result<()> {
        if self.expires <= now {
            return Err(Error::Conflict(UNAVAILABLE.into()));
        }
        if self.preview != preview_digest(self.operation, preview)? {
            return Err(Error::Conflict(STALE.into()));
        }
        Ok(())
    }
}

fn random_id() -> Result<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

fn arguments_bytes(arguments: JsonObject) -> Result<Vec<u8>> {
    let mut value = Value::Object(arguments);
    value.sort_all_objects();
    Ok(serde_json::to_vec(&value)?)
}

fn preview_digest(operation: Operation, preview: &Value) -> Result<[u8; 32]> {
    // A launch baseline only changes the review's comparison. The execution
    // must recheck the same inputs and current effects without retaining the baseline.
    let snapshot: BTreeMap<_, _> = preview
        .as_object()
        .ok_or_else(|| io::Error::other("execution preview must be an object"))?
        .iter()
        .filter(|(key, _)| operation != Operation::Launch || key.as_str() != "changed_assumptions")
        .collect();
    let mut hasher = Hasher::new();
    serde_json::to_writer(&mut hasher, &snapshot)?;
    Ok(hasher.finalize().into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binding_ignores_object_order_and_preserves_number_types() {
        let encode = |json| arguments_bytes(serde_json::from_str(json).unwrap()).unwrap();
        let arguments = encode(r#"{"z":{"a":3,"b":2},"a":1}"#);
        assert_eq!(arguments, encode(r#"{"a":1,"z":{"b":2,"a":3}}"#));
        assert_ne!(arguments, encode(r#"{"a":1.0,"z":{"b":2,"a":3}}"#));
    }

    #[test]
    fn approval_expires_at_its_deadline() {
        let now = Instant::now();
        let mut plans = Plans::default();
        plans.entries.insert("live".into(), plan(now + LIFETIME));
        plans.entries.insert("past".into(), plan(now));
        assert!(plans.take("past", Operation::Launch, b"{}", now).is_err());
        assert_eq!(plans.entries.len(), 1);
        assert!(plans.take("live", Operation::Launch, b"{}", now).is_ok());
    }

    #[test]
    fn wrong_tool_or_arguments_leave_a_plan_available_for_one_valid_attempt() {
        let now = Instant::now();
        let mut plans = Plans::default();
        plans.entries.insert("id".into(), plan(now + LIFETIME));
        assert!(plans.take("id", Operation::Resume, b"{}", now).is_err());
        assert!(
            plans
                .take("id", Operation::Launch, b"{\"x\":1}", now)
                .is_err()
        );
        assert!(plans.take("id", Operation::Launch, b"{}", now).is_ok());
        assert!(plans.take("id", Operation::Launch, b"{}", now).is_err());
    }

    #[test]
    fn approval_rejects_stale_preview_and_accepts_recheck_without_the_baseline() {
        let now = Instant::now();
        let plan = plan(now + LIFETIME);
        let same = json!({"source":{"size":1}, "changed_assumptions":null});
        let changed = json!({"source":{"size":2}, "changed_assumptions":null});
        assert!(plan.check(&same, now).is_ok());
        assert_eq!(plan.check(&changed, now).unwrap_err().to_string(), STALE);
        assert_eq!(
            plan.check(&same, now + LIFETIME).unwrap_err().to_string(),
            UNAVAILABLE
        );
    }

    fn plan(expires: Instant) -> Plan {
        Plan {
            expires,
            operation: Operation::Launch,
            arguments: Hasher::digest(b"{}").into(),
            preview: preview_digest(
                Operation::Launch,
                &json!({"source":{"size":1}, "changed_assumptions":{"x":1}}),
            )
            .unwrap(),
        }
    }
}
