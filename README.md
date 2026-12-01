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
