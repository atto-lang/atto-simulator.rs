mod input;
use std::{
    collections::{BTreeMap, VecDeque},
    io,
    process::ExitCode,
};

#[derive(Default)]
struct Actor<'a> {
    paused: bool,
    inbox: VecDeque<&'a str>,
}

enum Action<'a> {
    Down,
    Up,
    Step,
    Send(&'a str),
}

const MAX_BYTES: usize = 1024 * 1024;

#[derive(Clone, Copy)]
enum OutputFormat {
    Human,
    ReplayTsv,
}

fn simulate(input: &str, format: OutputFormat) -> Result<Vec<String>, String> {
    let mut script = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split_ascii_whitespace().collect();
        let parsed = match fields.as_slice() {
            [time, "down", actor] => Some((time, actor, Action::Down)),
            [time, "up", actor] => Some((time, actor, Action::Up)),
            [time, "step", actor] => Some((time, actor, Action::Step)),
            [time, "send", actor, payload] => Some((time, actor, Action::Send(payload))),
            _ => None,
        };
        let Some((time, actor, action)) = parsed else {
            return Err(format!(
                "line {}: expected TICK down/up/step ACTOR or TICK send ACTOR MESSAGE",
                index + 1
            ));
        };
        let tick = time
            .parse::<u64>()
            .map_err(|_| format!("line {}: invalid tick", index + 1))?;
        script.push((tick, index, *actor, action));
    }
    script.sort_unstable_by_key(|&(tick, index, _, _)| (tick, index));
    let mut actors: BTreeMap<&str, Actor<'_>> = BTreeMap::new();
    let mut transcript = Vec::new();
    let mut trace_bytes = 0;
    for (sequence, (tick, _, name, action)) in script.into_iter().enumerate() {
        let actor = actors.entry(name).or_default();
        let (kind, payload) = match action {
            Action::Down => {
                actor.paused = true;
                ("down", None)
            }
            Action::Up => {
                actor.paused = false;
                ("up", None)
            }
            Action::Step if actor.paused => ("paused", None),
            Action::Step => actor
                .inbox
                .pop_front()
                .map_or(("idle", None), |message| ("receive", Some(message))),
            Action::Send(message) if actor.paused => ("drop", Some(message)),
            Action::Send(message) => {
                actor.inbox.push_back(message);
                ("queue", Some(message))
            }
        };
        let mut line = match format {
            OutputFormat::Human => format!("{tick} {name} {kind}"),
            OutputFormat::ReplayTsv => format!("{sequence}\t{name}\t{kind}\t{tick}"),
        };
        if let Some(payload) = payload {
            line.push(' ');
            line.push_str(payload);
        }
        if matches!(format, OutputFormat::ReplayTsv) {
            // Include the newline written by println!, so replay can read the entire trace.
            trace_bytes += line.len() + 1;
            if trace_bytes > MAX_BYTES {
                return Err(format!("replay trace exceeds {MAX_BYTES} bytes"));
            }
        }
        transcript.push(line);
    }
    Ok(transcript)
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let format = match args.as_slice() {
        [] => OutputFormat::Human,
        [arg] if arg == "--replay-tsv" => OutputFormat::ReplayTsv,
        _ => return Err("unexpected arguments".into()),
    };
    let input = input::text(io::stdin().lock(), MAX_BYTES).map_err(|e| e.to_string())?;
    for line in simulate(&input, format)? {
        println!("{line}");
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ties_follow_source_order_and_outage_preserves_previous_mail() {
        let script = "3 up actor\n4 step actor\n1 send actor first\n1 down actor\n1 send actor lost\n2 step actor";
        let expected = [
            "1 actor queue first",
            "1 actor down",
            "1 actor drop lost",
            "2 actor paused",
            "3 actor up",
            "4 actor receive first",
        ];
        assert_eq!(simulate(script, OutputFormat::Human).unwrap(), expected);
        assert_eq!(simulate(script, OutputFormat::Human).unwrap(), expected);
    }

    #[test]
    fn refuses_bad_virtual_time() {
        assert!(simulate("-10 step a", OutputFormat::Human).is_err());
    }

    #[test]
    fn replay_limit_includes_the_final_newline() {
        let overhead = "0\ta\tqueue\t0 \n".len();
        let payload = "x".repeat(MAX_BYTES - overhead);
        let script = format!("0 send a {payload}");
        let trace = simulate(&script, OutputFormat::ReplayTsv).unwrap();
        assert_eq!(trace[0].len() + 1, MAX_BYTES);
        assert!(simulate(&format!("{script}x"), OutputFormat::ReplayTsv).is_err());
    }
}

#[cfg(test)]
mod bounded_history_tests {
    use super::*;

    #[test]
    fn simulator_matches_independent_event_ledger() {
        let actions = [
            ("down", None),
            ("up", None),
            ("step", None),
            ("send", Some("x")),
            ("send", Some("y")),
        ];
        // The oracle reconstructs state from completed events, not a mailbox queue.
        for length in 0..=5 {
            for mut code in 0..10_usize.pow(length) {
                let mut script = String::new();
                let mut history = Vec::new();
                let mut expected = Vec::new();
                for sequence in 0..length {
                    let choice = code % 10;
                    code /= 10;
                    let actor = ["a", "b"][choice / 5];
                    let (op, payload) = actions[choice % 5];
                    let prior: Vec<_> = history
                        .iter()
                        .copied()
                        .filter(|(name, _, _)| *name == actor)
                        .collect();
                    let paused = prior
                        .iter()
                        .rev()
                        .find(|(_, kind, _)| *kind == "down" || *kind == "up")
                        .is_some_and(|(_, kind, _)| *kind == "down");
                    let received = prior
                        .iter()
                        .filter(|(_, kind, _)| *kind == "receive")
                        .count();
                    let pending = prior
                        .iter()
                        .filter(|(_, kind, _)| *kind == "queue")
                        .nth(received)
                        .and_then(|(_, _, value)| *value);
                    let (kind, value) = match op {
                        "down" | "up" => (op, None),
                        "send" if paused => ("drop", payload),
                        "send" => ("queue", payload),
                        "step" if paused => ("paused", None),
                        "step" => pending.map_or(("idle", None), |v| ("receive", Some(v))),
                        _ => unreachable!(),
                    };
                    script.push_str(&format!("0 {op} {actor}"));
                    if let Some(p) = payload {
                        script.push(' ');
                        script.push_str(p);
                    }
                    script.push('\n');
                    history.push((actor, kind, value));
                    let mut row = format!("{sequence}\t{actor}\t{kind}\t0");
                    if let Some(v) = value {
                        row.push(' ');
                        row.push_str(v);
                    }
                    expected.push(row);
                }
                assert_eq!(
                    simulate(&script, OutputFormat::ReplayTsv).unwrap(),
                    expected,
                    "scenario: {script}"
                );
            }
        }
    }
}

#[cfg(test)]
mod virtual_tick_tests {
    use super::*;

    #[test]
    fn nonmonotonic_input_matches_independent_stable_selection() {
        // Five distinct operations, all source permutations, and three ticks
        // per source position: 120 * 3^5 = 29,160 scenarios.
        let ops = ["send a x", "down a", "send a y", "up a", "step a"];
        let mut scenarios = 0;
        for a in 0..5 {
            for b in 0..5 {
                for c in 0..5 {
                    for d in 0..5 {
                        for e in 0..5 {
                            let order = [a, b, c, d, e];
                            if (0..5).any(|i| !order.contains(&i)) {
                                continue;
                            }
                            for mut code in 0..3_usize.pow(5) {
                                let mut rows = Vec::new();
                                let mut script = String::new();
                                for op in order {
                                    let tick = code % 3;
                                    code /= 3;
                                    rows.push((tick, op));
                                    script.push_str(&format!("{tick} {}\n", ops[op]));
                                }
                                // Independent stable selection by scanning the
                                // remaining source rows; no sorting primitive.
                                let mut expected = Vec::new();
                                let mut pending = Vec::new();
                                let mut paused = false;
                                while !rows.is_empty() {
                                    let mut next = 0;
                                    for (i, row) in rows.iter().enumerate().skip(1) {
                                        if row.0 < rows[next].0 {
                                            next = i;
                                        }
                                    }
                                    let (tick, op) = rows.remove(next);
                                    let result = match op {
                                        0 | 2 => {
                                            let payload = if op == 0 { "x" } else { "y" };
                                            if paused {
                                                format!("drop\t{tick} {payload}")
                                            } else {
                                                pending.push(payload);
                                                format!("queue\t{tick} {payload}")
                                            }
                                        }
                                        1 => {
                                            paused = true;
                                            format!("down\t{tick}")
                                        }
                                        3 => {
                                            paused = false;
                                            format!("up\t{tick}")
                                        }
                                        4 if paused => format!("paused\t{tick}"),
                                        4 if pending.is_empty() => format!("idle\t{tick}"),
                                        4 => format!("receive\t{tick} {}", pending.remove(0)),
                                        _ => unreachable!(),
                                    };
                                    expected.push(format!("{}\ta\t{result}", expected.len()));
                                }
                                assert_eq!(
                                    simulate(&script, OutputFormat::ReplayTsv).unwrap(),
                                    expected,
                                    "scenario: {script}"
                                );
                                scenarios += 1;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(scenarios, 29_160);
    }
}
