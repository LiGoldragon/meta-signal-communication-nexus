//! The contract as the translator carries it through the shared adapter.
#![cfg(feature = "translating")]

use translator_contract::{Answered, Enveloping};

/// The Enveloping and Answered the adapter asks of a contract, written for
/// this one: the call is the input as read, and the answer the output.
fn carried<
    Call: Enveloping<Input = Call, Response = Response>,
    Response: Answered<Output = Response>,
>() {
}

#[test]
fn the_input_is_its_own_call_and_the_output_its_own_answer() {
    carried::<meta_signal_communication_nexus::Input, meta_signal_communication_nexus::Output>();
}

#[test]
fn an_answer_is_written_back_as_it_came() {
    let output =
        meta_signal_communication_nexus::Output::Unobserved(nexus::Unobserved::Unsubmitted);
    assert_eq!(
        <meta_signal_communication_nexus::Output as Answered>::answered(output.clone()).ok(),
        Some(output)
    );
}
