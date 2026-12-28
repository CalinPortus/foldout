//! Import pipeline: `graph.jsonl` to `atlas.db`. Reference: `docs/format.md`.
//!
//! Order of the stages: [`jsonl`] → [`fold`] → [`metrics`] → [`translate`] → [`write`].
//! [`import`] runs them all.

pub mod fold;
pub mod import;
pub mod jsonl;
pub mod metrics;
pub mod names;
pub mod open;
pub mod source;
pub mod translate;
pub mod tree;
pub mod write;

/// Version of `atlas.db` written by this crate.
pub const FORMAT_VERSION: u32 = 1;

/// SQL text of the schema.
pub const SCHEMA: &str = include_str!("../schema.sql");
