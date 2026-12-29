# Upgrades

## 0.12.0 — Logos

The declaration is now `logos/signal.logos`, checked with Logos Zero 55.0.0.
Use the Rust constant `LOGOS` in place of `ETHOS` to read its source. The
contract's declaration content is unchanged. This release pins
`signal-communication-nexus` 0.11.0 (`7c8fbea`); the other peer pins stay fixed.

The `translator-contract` pin remains `1bfe083`, a revision of Translator's
`night/translator-chosen` branch. That branch must remain available.

## 0.11.1 — on the translator as it was mended

No type changes: the revision of `translator-contract` moves to 1bfe083.

## 0.11.0 — on the chosen translator alone

`Set.TextBudget`, and the first field of `Configuration` with it, are gone: a text is read within its own length. `ConfigureRefused` carries the `Diagnostic` alone, and the output `Unobserved`, which the Nexus never gave, is gone. So is the feature `translating`.

## 0.10.0 — the programs are the translator's

`Configure.SecretReader`, `FlowProgram`, `Renderer` and `MatrixClient` are gone, and gone from `Configuration`: the translator is tuned to them on its own socket. `LastListen.Unsigned` carries a `SigningFailure`, `Unheard` a `MatrixFailure`, and `Missed.Untold` an `Untaken.[ CallFailure Answered.StandardOutput Unobserved ]` in place of its text.

## 0.9.1 — on signal-communication-nexus 0.8.0

A repin alone: no type of this contract changes.

## 0.9.0 — the intake is kept in memory alone

`QuarantinePriorIntake` and `SettlePublicUnknown` go, with their answers and
refusals, and with the kept calls, their continuity and the quarantined
messages. `HoldIntake`, `ReadIntake` and `ResumeIntake` stay, and answer
`IntakeStatus.{ IntakeMode RunningRequests LastListen ⟦ Missed ⟧ }`: the
mode, the requests running, what the last listen came to, and what was
missed since the start. No intake is held over a start. The greeting
changes: the Nexus, its translator and its clients move together.

## 0.8.0 — Communication configuration on the new Ethos

Regenerated from Ethos Zero 54.0.0 and Signal 20.0.0. The configured
`MediaSetting` is written `MediaStorage`, formerly `Set`. Move the
ordinary and meta contracts and their clients together; the greeting
changes. Write bare strings without guillemets.

The shared process call takes its output limit from Signal. Do not send
`Configure.OutputLimit`. The paired Nexus upgrades the last stored
Configuration format by dropping that field alone.

## 0.6.15

Adds ConfigureMedia and ReadMedia for the incoming picture directory and byte
ceiling. The existing Configuration and intake contracts keep their shapes.

## 0.6.6 — on Signal Communication 0.6.7 (sa40)

Repins Signal Communication to e6abe17 for inbox and reply verification. Meta vocabulary and greeting are unchanged.

## 0.6.5 — on Signal Communication 0.6.6 (g1eg)

Repins Signal Communication to 01de7e7 for typed short message references. The meta vocabulary and greeting are unchanged.

## 0.6.2 — on the restart pair (vtdy)

A repin alone: nexus moves to aaf1949, whose nexus-serving 0.10.1 reopens a socket a stopped pair left behind, and translator-contract to translator 86999b7, whose serving (0.9.6) and client (0.7.2) take that nexus. It pins signal-communication-nexus 0.6.3 (6630a68). The types, the digest and the wire form are unchanged.

## 0.6.1 — carried through the shared adapter (rs0z, with d827)

Under the new feature `translating`, `Input` is `translator_contract::Enveloping`, the call itself with its caller dropped, and `Output` is `translator_contract::Answered`, the answer as it came. The shared serving (translator-serving 0.9.3, translator-contract 0.2.0, c0bc2a8) asks them of every contract a translator names, and the orphan rule puts them here. Nothing else changes: not the types, the digest or the wire form. It pins signal-communication-nexus 0.6.2 (c871571).

## 0.6.0 — the Matrix client and the output limit (rs0z, with d827)

Two settings are appended, each at the end of `Set` and of `Configuration`, so every earlier one keeps its place:

- `MatrixClient.Program`: the program each Matrix call is made through, communication-matrix on mautrix-go. Its verb is its one argument, its request a JSON object on its standard input, its answer a JSON object on its standard output.
- `OutputLimit.Integer`: the bytes of output one program call may write, both pipes together. It bounds every program the translator runs, beside `CallTimeout`.

**The contract digest moved,** and the wire form of `Set` and `Configuration` changed, so the Nexus and its clients move together, and the Nexus upgrades the configuration it keeps.

**Pins.** nexus 0.15.0 (2cfaf66) and signal-communication-nexus 0.6.1 (ffea255), the d827 release. It lands after d827, repinned to the revisions it lands at.

## 0.5.1 — on signal-communication-nexus 0.6.0

The imported `Faculty` and `Diagnostic` now come from signal-communication-nexus 0.6.0 (`3cdfac5`, ip6l's CommunicateFile), so that the Nexus's graph holds one signal-communication-nexus. Neither imported type changed, and `ethos/signal.ethos` and the generated code are unchanged, so the contract digest and the wire form stay as in 0.5.0.

To upgrade: take signal-communication-nexus 0.6.0 with this release.

**Pins.** Those of 0.5.0, with signal-communication-nexus 0.6.0 (`3cdfac5`).

## 0.5.0 — the Signal 13 set, and an unobserved call is its own output

The contract moves onto the set the train takes: signal-communication-nexus 0.5.0 (`dbcbb56`), signal 13.0.0 (`5864ab8`), nexus 0.14.0 (`b2f872e`), datom-codec 0.40.0 (`740e59c`) and protos 0.37.0 (`e1d7e96`), with Ethos Zero 36.0.0 (`e6081fc`) generating `src/generated/signal.rs` and build-base `a019d3d`. The graph holds one of each. The derive is `datom_codec::Compositional`.

- The contract gains the output `Unobserved.Unobserved`, appended after `ConfigureRefused.ConfigurationRefusal`, imported as `:nexus:[ Unobserved ]` (the leading colon is the 33.0.0 form for a crate import, and `:signal_communication_nexus:[ Faculty Diagnostic ]` takes it too): `Unobserved.[ Unsubmitted Rejected.Rejection Unanswered ]`, as nexus 0.11.0 says a Signal answers it. `Unanswered` does not say whether the setting was recorded. The inputs are unchanged.
- Canonical Datom text of a headed structure with a next layer keeps its elements beneath the head, two spaces in from where the head starts; the tests' expected texts are reprinted.

**The contract digest moved.** `ethos/signal.ethos` changed (the imports and the output), and the greeting hashes its source, so a peer built before this release refuses the greeting with `ContractMismatch`. `Output` gained a variant, so its wire form changed. The Nexus and its clients move together.

To upgrade: take signal-communication-nexus 0.5.0, signal 13.0.0, nexus 0.14.0, datom-codec 0.40.0 and protos 0.37.0 with this release; match `Output::Unobserved(nexus::Unobserved)` beside the other outputs; derive `Compositional`; depend on `nexus` for `Unobserved`.

**Pins.** Generated by Ethos Zero 36.0.0 (`e6081fc`); signal-communication-nexus 0.5.0 (`dbcbb56`), signal 13.0.0 (`5864ab8`), nexus 0.14.0 (`b2f872e`), datom-codec 0.40.0 (`740e59c`), protos 0.37.0 (`e1d7e96`), build-base `a019d3d`.

## 0.4.2 — the public contract can continue an existing Matrix thread

On Signal Communication 0.4.1 (`1a850eb`), which appends
`CommunicateInThread.ThreadCommunication`, `CommunicatedInThread.EventId`,
the Matrix-thread identity types, and `Refusal.ThreadRoomChanged`. The Meta
Signal configuration wire is unchanged; this release moves its public Signal
pin so the Nexus and its clients share that contract.

**Pins.** signal-communication-nexus 0.4.1 (`1a850eb`); Ethos Zero, signal,
datom-codec and protos unchanged from 0.4.1.

## 0.4.1 — the living is the one account

On Signal Communication 0.4.0 (`4c18109`), whose refusals name who besides the machine and the living could read the room (szc8). `Living` is said whole: his Matrix user id is the one account whose words are heard, and the one account besides the machine a room the Nexus posts to may hold. The wire form is unchanged; the Ethos digest both ends greet with is new, so the Nexus and its clients move together.

**Pins.** Generated by Ethos Zero 32.2.2 (`ba38257`). signal-communication-nexus 0.4.0 (`4c18109`); signal, datom-codec and protos unchanged.

## 0.4.0 — the renderer

`Set` and `Configuration` gain `Renderer.{ Program ⟦ Argument ⟧ }`: the program that draws a chart, run with its arguments, with the Mermaid chart on its input and a PNG on its output (mg88). On Signal Communication 0.3.0 (`5d22644`).

**Pins.** Generated by Ethos Zero 32.2.2 (`ba38257`). signal-communication-nexus 0.3.0 (`5d22644`); signal, datom-codec and protos unchanged.

## 0.3.0 — a password or an access token

`Credential` says which secret its entry's first line is: `Credential.[ Password.Entry AccessToken.Entry ]`, with `Entry.String` the entry the secret reader reads (ifb9: the machine's matrix.org account, made through single sign-on, has no password). Datoms read `Configure.Credential.Password.«matrix.org/machine»` and `Configure.Credential.AccessToken.«matrix.org/machine»`; the bare `Configure.Credential.«…»` is gone.

**Pins.** Generated by Ethos Zero 32.2.2 (`ba38257`). signal-communication-nexus 0.2.0 (`6dd7c86`), signal, datom-codec and protos unchanged.

## 0.2.0 — a faculty alone is chosen

On Signal Communication 0.2.0 (`6dd7c86`): the choosing lists and the `Unthreaded` setting name a faculty alone, `{ Role Domain }`; the three-field address form (`Address.{ Aspect Topic Model }`) is gone (his word, m81l), and with it `Target`, `Aspect`, `Topic` and `Model`. Datoms read `Configure.Choosing.Listed.[ { Code Communication } { Direction System } ]` and `Configure.Unthreaded.Some.{ Direction System }`.

**Pins.** Generated by Ethos Zero 32.2.2 (`ba38257`). signal-communication-nexus 0.2.0 (`6dd7c86`). signal, datom-codec and protos unchanged.

## 0.1.0 — the first contract: the Communication Nexus's configuration, set one value at a time

`Configure.Set` records one setting and `Show` reads them all, answered by `Configured.Set`, `Shown.Configuration` or `ConfigureRefused.ConfigurationRefusal`.

**Pins.** Generated by Ethos Zero 32.2.2 (`ba38257`). signal-communication-nexus 0.1.0 (`8fce27c`). signal 11.2.0 (`4f5cbb9`), datom-codec 0.33.1 (`09a0526`), protos 0.33.0 (`c93b598`), build-base `4c0fca6`.
