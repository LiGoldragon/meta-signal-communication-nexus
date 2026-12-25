//! The meta contract written as Datom text and read back, through its public API.
#![cfg(feature = "datom")]

use datom_codec::{Actualizing, Budget, Composing, Datomizable, Potential};
use meta_signal_communication_nexus::{
    Argument, Choosing, ConfigurationRefusal, Credential, Entry, Input, IntakeCallId, Listening,
    MatrixClient, Output, Pause, Program, Renderer, Set, Unthreaded,
};
use nexus::{Rejection, Unobserved};
use protos::{Protosizable, ReaderBudget, Textualizable};
use signal_communication_nexus::{Domain, Faculty, Role};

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

fn faculty(role: &str, domain: &str) -> Faculty {
    Faculty {
        role: Role(role.into()),
        domain: Domain(domain.into()),
    }
}

#[test]
fn password_credential_round_trips_through_text() {
    assert_canonical(
        "Configure.Credential.Password.matrix.org/machine",
        "Configure.Credential.Password.matrix.org/machine",
        &Input::Configure(Set::Credential(Credential::Password(Entry(
            "matrix.org/machine".into(),
        )))),
    );
}

#[test]
fn access_token_credential_round_trips_through_text() {
    assert_canonical(
        "Configure.Credential.AccessToken.matrix.org/machine",
        "Configure.Credential.AccessToken.matrix.org/machine",
        &Input::Configure(Set::Credential(Credential::AccessToken(Entry(
            "matrix.org/machine".into(),
        )))),
    );
}

#[test]
fn listed_choosing_round_trips_through_text() {
    assert_canonical(
        "Configure.Choosing.Listed.[ { Code Communication } { Direction System } ]",
        "Configure.Choosing.Listed.[\n  { Code Communication }\n  { Direction System } ]",
        &Input::Configure(Set::Choosing(Choosing::Listed(vec![
            faculty("Code", "Communication"),
            faculty("Direction", "System"),
        ]))),
    );
}

#[test]
fn some_unthreaded_round_trips_through_text() {
    assert_round_trip(
        "Configure.Unthreaded.Some.{ Direction System }",
        &Input::Configure(Set::Unthreaded(Unthreaded(Some(faculty(
            "Direction",
            "System",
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

#[test]
fn renderer_round_trips_through_text() {
    assert_canonical(
        "Configure.Renderer.{ /run/current-system/sw/bin/communication-render [ «{ default white 2 1600 4000 }» ] }",
        "Configure.Renderer.{\n  /run/current-system/sw/bin/communication-render\n  [ «{ default white 2 1600 4000 }» ] }",
        &Input::Configure(Set::Renderer(Renderer {
            program: Program("/run/current-system/sw/bin/communication-render".into()),
            argument_vector: vec![Argument("{ default white 2 1600 4000 }".into())],
        })),
    );
}

#[test]
fn matrix_client_round_trips_through_text() {
    assert_round_trip(
        "Configure.MatrixClient./run/current-system/sw/bin/communication-matrix",
        &Input::Configure(Set::MatrixClient(MatrixClient(Program(
            "/run/current-system/sw/bin/communication-matrix".into(),
        )))),
    );
}

#[test]
fn the_shared_process_limit_is_not_a_setting() {
    let error = Potential::<Input>::from("Configure.OutputLimit.8388608")
        .actualize(&mut Budget {
            remaining: 4096,
            reader: ReaderBudget::try_from(4096usize).unwrap(),
            depth: 0,
            maximum_depth: 64,
        })
        .expect_err("the shared bound cannot be set here");
    assert_eq!(error.path, vec![1]);
}

#[test]
fn an_unsubmitted_call_round_trips_as_unobserved() {
    assert_round_trip(
        "Unobserved.Unsubmitted",
        &Output::Unobserved(Unobserved::Unsubmitted),
    );
}

#[test]
fn an_unanswered_call_round_trips_as_unobserved() {
    assert_round_trip(
        "Unobserved.Unanswered",
        &Output::Unobserved(Unobserved::Unanswered),
    );
}

#[test]
fn a_transport_rejection_round_trips_as_unobserved() {
    for (text, rejection) in [
        ("Unobserved.Rejection.Unadmitted", Rejection::Unadmitted),
        ("Unobserved.Rejection.Undecodable", Rejection::Undecodable),
    ] {
        assert_round_trip(text, &Output::Unobserved(Unobserved::Rejection(rejection)));
    }
}

#[test]
fn a_translator_setting_refusal_remains_a_domain_refusal() {
    assert_round_trip(
        "ConfigureRefused.TranslatorSetting",
        &Output::ConfigureRefused(ConfigurationRefusal::TranslatorSetting),
    );
}

#[test]
fn intake_calls_round_trip_without_a_matrix_identifier() {
    for (written, input) in [
        ("HoldIntake", Input::HoldIntake),
        ("ReadIntake", Input::ReadIntake),
        ("QuarantinePriorIntake", Input::QuarantinePriorIntake),
        ("ResumeIntake", Input::ResumeIntake),
    ] {
        assert_round_trip(written, &input);
    }
    let status: Output = read(
        "IntakeRead.{ Held [ { 9 MatrixBatch } ] [ { 4 PublicRequest } ] CheckpointKept [ m123 ] }",
    );
    let Output::IntakeRead(status) = status else {
        panic!("the read did not return intake custody");
    };
    assert_eq!(status.admitted_calls.0[0].intake_call_id.0, 9);
    assert_eq!(status.unsettled_calls.0[0].intake_call_id.0, 4);
    assert_eq!(status.quarantined_messages.0[0].0, "m123");
}

#[test]
fn each_intake_call_has_its_own_typed_success() {
    use meta_signal_communication_nexus::{Answerable, Answering, Configuration, IntakeStatus};
    struct Fixture;
    impl Answering for Fixture {
        fn configure(&self, set: &Set) -> Result<Set, Output> {
            Ok(set.clone())
        }

        fn show(&self) -> Result<Configuration, Output> {
            panic!("the test only reads intake");
        }

        fn configure_media(
            &self,
            storage: &meta_signal_communication_nexus::MediaStorage,
        ) -> Result<meta_signal_communication_nexus::MediaStorage, Output> {
            Ok(storage.clone())
        }

        fn read_media(&self) -> Result<meta_signal_communication_nexus::MediaSetting, Output> {
            Ok(meta_signal_communication_nexus::MediaSetting::Unset)
        }

        fn hold_intake(&self) -> Result<IntakeStatus, Output> {
            self.read_intake()
        }

        fn read_intake(&self) -> Result<IntakeStatus, Output> {
            Ok(read("{ Held [] [] CheckpointKept [] }"))
        }

        fn quarantine_prior_intake(&self) -> Result<IntakeStatus, Output> {
            self.read_intake()
        }

        fn resume_intake(&self) -> Result<IntakeStatus, Output> {
            self.read_intake()
        }

        fn settle_public_unknown(&self, id: &IntakeCallId) -> Result<IntakeCallId, Output> {
            Ok(*id)
        }
    }
    let media: meta_signal_communication_nexus::MediaStorage =
        read("{ /var/lib/communication-media 33554432 }");
    let configure = Input::ConfigureMedia(media.clone());
    assert_round_trip(
        "ConfigureMedia.{ /var/lib/communication-media 33554432 }",
        &configure,
    );
    assert_round_trip("ReadMedia", &Input::ReadMedia);
    assert_eq!(configure.answer(&Fixture), Output::MediaConfigured(media));
    assert_eq!(Input::ReadMedia.answer(&Fixture), read("MediaRead.Unset"));
    let held = Fixture.read_intake().unwrap();
    assert_eq!(
        Input::HoldIntake.answer(&Fixture),
        Output::IntakeHeld(held.clone())
    );
    assert_eq!(
        Input::ReadIntake.answer(&Fixture),
        Output::IntakeRead(held.clone())
    );
    assert_eq!(
        Input::QuarantinePriorIntake.answer(&Fixture),
        Output::PriorIntakeQuarantining(held.clone())
    );
    assert_eq!(
        Input::ResumeIntake.answer(&Fixture),
        Output::IntakeResumed(held)
    );
    assert_eq!(
        Input::SettlePublicUnknown(IntakeCallId(4)).answer(&Fixture),
        Output::PublicUnknownRecorded(IntakeCallId(4))
    );
}

#[test]
fn public_unknown_is_an_explicit_outcome_in_the_wire_contract() {
    assert_round_trip(
        "SettlePublicUnknown.12353",
        &Input::SettlePublicUnknown(IntakeCallId(12353)),
    );
    assert_round_trip(
        "PublicUnknownRecorded.12353",
        &Output::PublicUnknownRecorded(IntakeCallId(12353)),
    );
}
