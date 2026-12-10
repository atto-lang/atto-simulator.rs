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
