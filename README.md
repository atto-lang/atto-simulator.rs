# Run deterministic mailbox and outage scenarios

Simulate FIFO mailboxes under a virtual clock. An outage pauses processing and drops new deliveries, while already queued messages survive until recovery. Events at the same tick run in file order.

## Input

Each row is `TICK down ACTOR`, `TICK up ACTOR`, `TICK step ACTOR`, or `TICK send ACTOR MESSAGE`. Identifiers and payloads are single tokens.

## Run

```sh
cargo run --locked < examples/outage.txt
```

Expected stdout:

```text
0 alpha queue before
1 alpha down
1 alpha drop lost
2 alpha paused
2 beta queue independent
2 beta receive independent
3 alpha up
3 alpha queue after
4 alpha receive before
4 alpha receive after
```

A valid scenario exits 0. Malformed scripts exit 2.

Run the Rust tests with `cargo test --locked`.

## Future work

The simulator executes an abstract script. Running arbitrary Atto actors, controlling real networks and generating seeded fault workloads are future work.

## Input limits

Standard input is limited to 1 MiB.

## Repository-specific AI execution handoff (proposed)

### Scope and ownership

Deterministic abstract actor/mailbox simulation, not the production scheduler. Existing `src/main.rs` sorts events by virtual tick and input order; outage semantics drop new sends but preserve already queued messages.

### Architecture and integration

Proposed modules: scenario.rs, clock.rs, mailbox.rs, faults.rs, replay.rs; fixtures/ for pinned schedules. Coordinate with atto-model-checker.rs, atto-protocol-verification, runtime adapters and std.theatre. Proposed paths are not assertions about the current tree. Inspect existing source and reuse existing code before introducing new modules.

### Phased delivery

- [ ] Preserve current event grammar and FIFO transcript.
- [ ] Add versioned seed/virtual clock and bounded queue policy.
- [ ] Model cancellation, failure and recovery explicitly.
- [ ] Generate replayable schedules and counterexamples.
- [ ] Compare executed runtime traces against model.

### Acceptance and verification

Prove within declared bounds that receives are FIFO, paused actors cannot receive, pre-outage messages survive, and independent actors do not alter each other's state. Check deliberate LIFO and outage-clear mutants. Do not infer delivery guarantees for production actors.

Run applicable locked Rust tests, formatting and strict lint checks; record actual commands, toolchain, exact head/tree, test counts, negative controls and results. Record compiler parity separately for Java, Rust, LLVM, .NET, Cranelift, Wasm, JS, Forge and Wasmtime when applicable. Use [atto-spec](https://github.com/atto-lang/atto-spec), [compiler parity](https://github.com/atto-lang/atto-compilers-parity-testing) and [platform conformance](https://github.com/atto-lang/atto-platform-conformance). Host tests, bounded models, solver proofs and compiled guest tests are different evidence classes. UNKNOWN and zero-step CI are not PASS.

### AI agent instructions

Read [organization AGENTS.md](https://github.com/atto-lang/.github/blob/main/AGENTS.md) and local instructions; inspect current main and competing/legacy PRs. Stack dependent work, resolve conflicts semantically, and requalify changed trees. Use scoped draft PRs with evidence and explicit blockers. Alternate private CI requires independently authorized exact source/destination transfer and verified tree identity, never cross-org credentials. Do not bypass review or branch protections. Update this plan with exact evidence and next smallest independently testable slice.
