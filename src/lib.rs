//! The Communication Nexus's meta vocabulary: its configuration, set one
//! value at a time, and the readout of what is recorded. The text budget is
//! the translator's own setting, which the translator answers itself; every
//! other setting is the Nexus's. An unobserved emission is answered
//! separately, not as a refusal: `Unsubmitted` and `Rejected` mean nothing was
//! done, and only `Unanswered` leaves unknown whether the setting was recorded.

// The generated `Output` carries the whole `Configuration` in one variant,
// which is the contract's shape; the lint is allowed for it.
#![allow(clippy::large_enum_variant)]

mod generated {
    pub mod signal;
}

pub use generated::signal::*;

/// The contract's authored Ethos, whose digest both ends of a connection
/// greet with.
pub const ETHOS: &str = include_str!("../ethos/signal.ethos");

impl signal::Contracted for Input {
    const CONTRACT_SOURCE: &'static str = ETHOS;
}
