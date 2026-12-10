//! The meta contract written as Datom text and read back, through its public API.
#![cfg(feature = "datom")]

use datom_codec::{Actualizing, Budget, Composing, Datomizable, Potential};
use meta_signal_communication_nexus::{
    Choosing, Credential, Input, Listening, Output, Pause, Set, Unthreaded,
};
use protos::{Protosizable, ReaderBudget, Textualizable};
use signal_communication_nexus::{
    Address_Data, Aspect, Domain, Faculty_Data, Model, Role, Target, Topic,
};

fn text<T: Datomizable>(value: &T) -> String {
    value.datomize(Vec::new()).protosize().textualize()
}

fn read<T: Composing>(text: &str) -> T {
    let mut budget = Budget {
        remaining: 4096,
        reader: ReaderBudget::try_from(4096usize).unwrap(),
        depth: 0,
        maximum_depth: 64,
    };
    Potential::<T>::from(text)
        .actualize(&mut budget)
        .expect("read the datom text")
}

/// The text reads to the value, and the value prints as the canonical text,
/// which reads to the same value.
fn assert_canonical<T: Composing + Datomizable + PartialEq + std::fmt::Debug>(
    source: &str,
    canonical: &str,
    expected: &T,
) {
    assert_eq!(&read::<T>(source), expected);
    assert_eq!(text(expected), canonical);
    assert_eq!(&read::<T>(canonical), expected);
}

fn assert_round_trip<T: Composing + Datomizable + PartialEq + std::fmt::Debug>(
    source: &str,
    expected: &T,
) {
    assert_canonical(source, source, expected);
}

fn faculty() -> Target {
    Target::Faculty(Faculty_Data {
        role: Role("Direction".into()),
        domain: Domain("Code".into()),
    })
}

fn address() -> Target {
    Target::Address(Address_Data {
        aspect: Aspect("Mind".into()),
        topic: Topic("communication".into()),
        model: Model("Opus".into()),
    })
}

#[test]
fn credential_round_trips_through_text() {
    assert_canonical(
        "Configure.Credential.«matrix.org/machine»",
        "Configure.Credential.matrix.org/machine",
        &Input::Configure(Set::Credential(Credential("matrix.org/machine".into()))),
    );
}

#[test]
fn listed_choosing_round_trips_through_text() {
    assert_canonical(
        "Configure.Choosing.Listed.[ Faculty.{ Direction Code } Address.{ Mind communication Opus } ]",
        "Configure.Choosing.Listed.[ Faculty.{ Direction Code }\n                            Address.{ Mind communication Opus } ]",
        &Input::Configure(Set::Choosing(Choosing::Listed(vec![faculty(), address()]))),
    );
}

#[test]
fn some_unthreaded_round_trips_through_text() {
    assert_round_trip(
        "Configure.Unthreaded.Some.Faculty.{ Direction System }",
        &Input::Configure(Set::Unthreaded(Unthreaded(Some(Target::Faculty(
            Faculty_Data {
                role: Role("Direction".into()),
                domain: Domain("System".into()),
            },
        ))))),
    );
}

#[test]
fn no_unthreaded_round_trips_through_text() {
    assert_round_trip(
        "Configure.Unthreaded.None",
        &Input::Configure(Set::Unthreaded(Unthreaded(None))),
    );
}

#[test]
fn listening_round_trips_through_text() {
    assert_round_trip(
        "Configure.Listening.30",
        &Input::Configure(Set::Listening(Listening(30))),
    );
}

#[test]
fn show_round_trips_through_text() {
    assert_round_trip("Show", &Input::Show);
}

#[test]
fn configured_pause_round_trips_through_text() {
    assert_round_trip(
        "Configured.Pause.10",
        &Output::Configured(Set::Pause(Pause(10))),
    );
}
