//! Acceptance trials O1 to O17 of the hydraulic openings (O12 is the
//! openings_cost example), written from OUVERTURES.md version 3.1 alone. Every
//! limit is the one of its table of trials; none may be moved after a run. The
//! hydraulic laws are recomputed in `openings/law.rs`, never taken from the
//! engine.
//!
//! Run with: RAYON_NUM_THREADS=6 cargo test --profile ci -p hydroflow-engine
//! --test openings -- --test-threads=6 --nocapture

#[path = "openings/basins.rs"]
mod basins;
#[path = "openings/closed.rs"]
mod closed;
#[path = "openings/current.rs"]
mod current;
#[path = "openings/law.rs"]
mod law;
#[path = "openings/passages.rs"]
mod passages;
#[path = "openings/reference.rs"]
mod reference;
#[path = "openings/scene.rs"]
mod scene;
#[path = "openings/steady.rs"]
mod steady;
#[path = "openings/symmetry.rs"]
mod symmetry;
#[path = "openings/terrain.rs"]
mod terrain;
#[path = "openings/weirs.rs"]
mod weirs;
