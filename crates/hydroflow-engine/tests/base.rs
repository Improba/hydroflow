//! Acceptance tests D1 to D5 of the 2D base engine (SOCLE.md v2.2 and
//! SOCLE-2D.md). Every balance and equation is recomputed here from h, u, v and
//! the face fluxes. Test thresholds were fixed before the engine was written.
//!
//! Run with: RAYON_NUM_THREADS=5 cargo test --profile ci -p hydroflow-engine
//! --test base -- --test-threads=5 --nocapture
//! BASE_SEED=n replays one random terrain of D3.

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
#[path = "base/images.rs"]
mod images;
#[path = "base/physics.rs"]
mod physics;
#[path = "base/radial.rs"]
mod radial;
