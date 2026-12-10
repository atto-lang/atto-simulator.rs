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
