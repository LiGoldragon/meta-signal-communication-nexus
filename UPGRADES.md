# Upgrades

## 0.6.4 — the composed greeting, on the train’s generator (fyy5, kbba)

Upgrade from 0.6.2: `Input::greeting()` now carries the canonical contract composed with `signal_communication_nexus::DIGEST` and then `nexus::DIGEST`. Its digest changes from `-7090783598654747280` to `-2302633821695613921`. The greeting and receipt keep their frame layout; mixed old and new peers refuse one another. Move the Nexus, its translator, and its ordinary and meta clients together. No Matrix migration is needed.

The branch-only 0.6.3 candidate (`6214f3b`, never deployed) used Ethos Zero 41.0.1. This release uses the same Ethos Zero 41.0.0 (`ab7a180`) as nexus’s build dependency; regeneration is byte-identical to the candidate and reports no omitted digest edges. The public contract is now signal-communication-nexus 0.6.5 (`9e9f078`). The remaining pins are unchanged from the candidate.

## 0.6.3 — branch-only candidate, not deployed (fyy5)

Ethos Zero 41.0.1 (`f7c5925`) now generates `Input`’s `signal::Contracted` implementation. It greets with the exported `DIGEST`: the canonical contract composed with `signal_communication_nexus::DIGEST` and then `nexus::DIGEST`, rather than a hash of the authored file alone. Generation reports no omitted digest edges. The hand-written implementation and its source string `ETHOS` are removed.

The greeting digest moves from `-7090783598654747280` to `-2302633821695613921`. The greeting and receipt keep their wire shape; an old peer and a new one refuse each other’s digest. The request and response types are unchanged. Move the Communication Nexus, its translator, and all ordinary and meta clients together. No Matrix upgrade is needed.

**Pins.** signal-communication-nexus 0.6.4 (`06106ba`), Signal 16.0.0 (`f8483cd`), nexus 0.17.0 (`7708f8f`), shared translator 0.13.0 (`ec49803`), translator-contract 0.4.0 (`2d7f0e5`), datom-codec 0.41.0 (`f95ddde`) and protos 0.37.0 (`e1d7e966`).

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
