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

/// The translator carries each call to the Nexus as it was read: the
/// Nexus's socket keeps nobody out, so the caller goes no further.
#[cfg(feature = "translating")]
impl translator_contract::Enveloping for Input {
    type Caller = shared_translator::Caller;
    type Input = Input;
    type Response = Output;

    fn enveloped(_caller: shared_translator::Caller, input: Input) -> Self {
        input
    }
}

/// Each answer is written back as it came: every answer the Nexus gives is
/// one of the contract's outputs.
#[cfg(feature = "translating")]
impl translator_contract::Answered for Output {
    type Output = Output;

    fn answered(response: Output) -> Result<Output, translator_contract::NexusFailure> {
        Ok(response)
    }
}
