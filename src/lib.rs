//! The Communication Nexus's meta vocabulary: its configuration, set one
//! value at a time, and the readout of what is recorded; and its intake, held,
//! read and let go on.

// The generated `Output` carries the whole `Configuration` in one variant,
// which is the contract's shape; the lint is allowed for it.
#![allow(clippy::large_enum_variant)]

mod generated {
    pub mod signal;
}

pub use generated::signal::*;

/// The contract’s authored Ethos.
pub const ETHOS: &str = include_str!("../ethos/signal.ethos");
