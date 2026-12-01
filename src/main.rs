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

fn simulate(input: &str) -> Result<Vec<String>, String> {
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
    for (tick, _, name, action) in script {
        let actor = actors.entry(name).or_default();
        let result = match action {
            Action::Down => {
                actor.paused = true;
                "down".into()
            }
            Action::Up => {
                actor.paused = false;
                "up".into()
            }
            Action::Step if actor.paused => "paused".into(),
            Action::Step => actor
                .inbox
                .pop_front()
                .map_or_else(|| "idle".into(), |message| format!("receive {message}")),
            Action::Send(message) if actor.paused => format!("drop {message}"),
            Action::Send(message) => {
                actor.inbox.push_back(message);
                format!("queue {message}")
            }
        };
        transcript.push(format!("{tick} {name} {result}"));
    }
    Ok(transcript)
}

fn run() -> Result<(), String> {
    if std::env::args_os().len() != 1 {
        return Err("unexpected arguments".into());
    }
    let input = input::text(io::stdin().lock(), 1024 * 1024).map_err(|e| e.to_string())?;
    for line in simulate(&input)? {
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
        assert_eq!(simulate(script).unwrap(), expected);
        assert_eq!(simulate(script).unwrap(), expected);
    }

    #[test]
    fn refuses_bad_virtual_time() {
        assert!(simulate("-10 step a").is_err());
    }
}
