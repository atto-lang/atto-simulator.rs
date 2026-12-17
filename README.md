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

## Export a replay transcript

```sh
cargo run --locked -- --replay-tsv < examples/outage.txt > trace.tsv
```

Run [atto-replay](https://github.com/atto-lang/atto-replay.rs) with a baseline
trace and this candidate trace to compare the first differing event. Use
separate files for separate executions.

Each record has four tab-separated fields: `SEQUENCE ACTOR KIND VALUE`.
The sequence starts at zero after sorting by virtual tick and source order.
The value contains the canonical unsigned decimal tick, followed by one
space and the original payload for queue, receive and drop events.
Other events contain just the tick. The default human-readable output is
unchanged. This format preserves virtual timing as well as event ordering.

Replay export is limited to 1 MiB including newlines, matching the current
replay reader limit. An oversized trace or invalid script exits 2 without
printing a partial trace. Empty scenarios produce an empty trace.
These are simulated events, not captured production runtime schedules.

Run the Rust tests with `cargo test --locked`.

## Future work

The simulator executes an abstract script. Running arbitrary Atto actors, controlling real networks and generating seeded fault workloads are future work.

## Input limits

Standard input is limited to 1 MiB.


<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang scientific and actor-system simulation CLI.

### Responsibilities

Discrete-event simulation, numerical differential equations and virtual time.

### Command-line interface

Target launcher interface:

```bash
atto simulate --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-simulator.rs |
| Language | Rust |
| Category | simulation |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, simulation |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
