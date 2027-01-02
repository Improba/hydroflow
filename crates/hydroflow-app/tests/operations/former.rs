//! Takes away the warnings added since the recorded digests of earlier programs.

use sha2::{Digest, Sha256};

use super::{TestRoot, json};

/// What every staggered study is told since S-24 of the limits.
const S24: &str = "Experimental scheme: maximum levels can be too high where a steep front reflects \
    or meets slow water. A finer grid does not help.";

/// SHA-256 of the events without the warnings that came later: no friction, the limit of the
/// staggered scheme, and inflow that touches outflow. The level at the exit of this river calls for
/// the last with the staggered scheme only.
pub(super) fn former_events(root: &TestRoot, id: &str, scheme: &str) -> String {
    let events = std::fs::read_to_string(root.0.join(id).join("events.jsonl")).unwrap();
    let recent = |line: &&str| {
        line.contains("Water entered beside water leaving")
            || line.contains("Speed along the side can be wrong there")
            || line.contains("No friction:")
            || line.contains(S24)
    };
    let (added, former): (Vec<_>, Vec<_>) = events.split_inclusive('\n').partition(recent);
    assert_eq!(added.len(), if scheme == "staggered" { 4 } else { 1 });
    format!("{:x}", Sha256::digest(former.concat()))
}

/// An estimate as told before, once the text of S-24 is taken from its assumptions.
pub(super) fn former_estimate(told: String, scheme: &str) -> String {
    let added = format!("{},", json!(S24));
    assert_eq!(told.contains(&added), scheme == "staggered");
    told.replace(&added, "")
}
