//! Acceptance tests of the grid divided in places. Names and limits are those of its table of
//! trials, fixed before the engine was written; none may be moved after a run.
//!
//! The long trials, G11, G10b below Froude 3 and G12 without division:
//! cargo test --release -p hydroflow-engine --test divided -- --ignored --nocapture

#[path = "divided/against_base.rs"]
mod against_base;
#[path = "divided/current.rs"]
mod current;
#[path = "divided/flood.rs"]
mod flood;
#[path = "divided/prototype.rs"]
mod prototype;
#[path = "divided/random.rs"]
mod random;
#[path = "divided/sides.rs"]
mod sides;
#[path = "divided/stability.rs"]
mod stability;
#[path = "divided/tools.rs"]
mod tools;
