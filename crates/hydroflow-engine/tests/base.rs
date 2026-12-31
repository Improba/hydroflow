//! Acceptance tests D1 to D9 (D6 is the base_cost example) of the explicit 2D
//! base engine, written from SOCLE-3 (version 3.3) alone. Every limit is the one
//! of its table of trials; none may be moved after a run.
//!
//! Run with: RAYON_NUM_THREADS=4 cargo test --release -p hydroflow-engine
//! --test base -- --test-threads=4 --nocapture
//! BASE_SEED=n replays one random terrain of D3 or D4.

#[path = "base/audit.rs"]
mod audit;
#[path = "base/case.rs"]
mod case;
#[path = "base/d1.rs"]
mod d1;
#[path = "base/d2.rs"]
mod d2;
#[path = "base/d3.rs"]
mod d3;
#[path = "base/d4.rs"]
mod d4;
#[path = "base/d5.rs"]
mod d5;
#[path = "base/d7.rs"]
mod d7;
#[path = "base/d8.rs"]
mod d8;
#[path = "base/d9.rs"]
mod d9;
#[path = "base/exact.rs"]
mod exact;
#[path = "base/images.rs"]
mod images;
#[path = "base/physics.rs"]
mod physics;
#[path = "base/radial.rs"]
mod radial;
