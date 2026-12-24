# meta-signal-communication-nexus

The Communication Nexus's meta wire contract: its configuration, set one value at a time, and the readout of what is recorded. The text budget is the translator's own setting, which the translator answers itself; every other setting is the Nexus's.

Every type is generated from `ethos/signal.ethos` by Ethos Zero 36.0.0 into `src/generated/signal.rs`; the `generated` check regenerates it and refuses a committed file that differs. `Faculty`, the faculty name alone `{ Role Domain }`, and `Diagnostic` are imported from `signal-communication-nexus`, and `Unobserved` from `nexus`.

## Inputs

`Configure.Set` sets one value; `Show` asks for the whole configuration. `Set` is one of `TextBudget`, `Credential.[ Password.Entry AccessToken.Entry ]` (the entry the account's secret is kept in, and which secret its first line is: the account's password or an access token of it), `SecretReader`, `Living` (his Matrix user id: the one account whose words are heard, and the one account besides the machine a room the Nexus posts to may hold), `Device`, `FlowProgram`, `Listening` (seconds one listen waits), `CallTimeout`, `Pause` (seconds before a failed listen is tried again), `Choosing.[ Everyone Listed.⟦ Faculty ⟧ ]`, `Unthreaded.Option<Faculty>` (where his words in no thread go) `Renderer.{ Program ⟦ Argument ⟧ }` (the program that draws a chart, run with its arguments, the Mermaid chart on its input and a PNG on its output), `MatrixClient.Program` (the program each Matrix call is made through: its verb the one argument, a JSON request on its input, a JSON answer on its output) and `OutputLimit` (bytes of output one program call may write, both pipes together).

```datom
Configure.Credential.Password.«matrix.org/machine»
Configure.Credential.AccessToken.«matrix.org/machine»
Configure.Choosing.Listed.[ { Code Communication } { Direction System } ]
Configure.Unthreaded.Some.{ Direction System }
Configure.Unthreaded.None
Configure.Renderer.{ /run/current-system/sw/bin/communication-render [ «{ default white 2 1600 4000 }» ] }
Configure.Listening.30
Show
```

## Outputs

`Configured.Set` answers a `Configure` with the value recorded, `Shown.Configuration` answers `Show` with every setting as an `Option`, and `ConfigureRefused.ConfigurationRefusal` is `InvalidTextBudget.TextBudget`, `TranslatorSetting` or `Unrecorded.Diagnostic`. `Unobserved.Unobserved`, imported from `nexus` as `:nexus:[ Unobserved ]`, answers a call whose outcome the Nexus did not observe (`Unsubmitted`, `Rejected.Rejection` or `Unanswered`); it is the contract's own output beside the refusal, and `Unanswered` does not say whether the setting was recorded.

```datom
Configured.Pause.10
Unobserved.Unanswered
```

The codec prints a bare symbol where a string has none of the characters that need guillemets (`Password.«matrix.org/machine»` reads and prints as `Password.matrix.org/machine`), and prints a headed structure with a next layer with its elements beneath the head, two spaces in from where the head starts (`Configure.Choosing.Listed.[\n  { Code Communication }\n  { Direction System } ]`); the compact and the canonical forms read to the same value.

## Features

`datom` adds the Datom Codec derives to every type, and carries `nexus/datom`, `signal/datom` and `signal-communication-nexus/datom`. `tests/datom_contract.rs` runs under it.

## Intake boundary

`HoldIntake` closes admission for the public socket and the next Matrix poll. It does not cancel a call already admitted. `ReadIntake` reports running calls separately from durable unsettled records, a checkpoint classification, and short references for quarantined events. A hold is drained only when both call lists are empty. A limited timeline is not a checkpoint.

For an explicitly supervised predecessor handoff, `QuarantinePriorIntake` is available on an otherwise settled held owner with an inherited cursor. It allows only a nonwaiting sync and retains short references without dispatching those events to Flow. Its complete checkpoint returns the owner to Held. `ResumeIntake` does not clear unsettled work, ignore a limited timeline, or adopt an inherited cursor without quarantine.

`SettlePublicUnknown.<id>` records an unsettled public request's outcome as
unknown while intake is Held. It acts on one ID. It neither retries the
request nor claims success or failure. `PublicUnknownRecorded.<id>` attests
to the durable unknown record; submitting the same settlement again while
Held reads back that record. This does not resume intake.
