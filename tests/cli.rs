use std::io::Write;
use std::process::{Command, Output, Stdio};

fn invoke(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_atto-simulator"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("launch tool");
    if let Err(error) = child
        .stdin
        .take()
        .expect("pipe stdin")
        .write_all(input.as_bytes())
    {
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }
    child.wait_with_output().expect("collect output")
}

fn check(args: &[&str], input: &str, code: i32, expected: &str) {
    let result = invoke(args, input);
    let stderr = String::from_utf8(result.stderr).expect("UTF-8 diagnostics");
    assert_eq!(result.status.code(), Some(code), "{stderr}");
    if code == 2 {
        assert!(
            result.stdout.is_empty(),
            "invalid input published partial stdout"
        );
        assert!(
            stderr.contains(expected),
            "expected {expected:?} in {stderr:?}"
        );
    } else {
        assert!(stderr.is_empty(), "{stderr}");
        assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
    }
}

#[test]
fn isolates_fifo_mailboxes() {
    check(&[], "0 send b ready\n0 send a first\n0 send a second\n0 step a\n0 step b\n0 step a\n", 0, "0 b queue ready\n0 a queue first\n0 a queue second\n0 a receive first\n0 b receive ready\n0 a receive second\n");
}

#[test]
fn rejects_unused_options() {
    check(&["--unknown"], "", 2, "unexpected arguments");
}

#[test]
fn rejects_oversized_standard_input_before_parsing() {
    check(
        &[],
        &" ".repeat(1024 * 1024 + 1),
        2,
        "input exceeds 1048576 bytes",
    );
}

#[test]
fn exports_replay_records_with_ticks_and_source_order() {
    let script = "4 step a\n1 send a first\n1 down a\n1 send a lost\n2 step a\n2 send b π\n2 step b\n3 up a\n5 step a\n";
    let expected = concat!(
        "0\ta\tqueue\t1 first\n",
        "1\ta\tdown\t1\n",
        "2\ta\tdrop\t1 lost\n",
        "3\ta\tpaused\t2\n",
        "4\tb\tqueue\t2 π\n",
        "5\tb\treceive\t2 π\n",
        "6\ta\tup\t3\n",
        "7\ta\treceive\t4 first\n",
        "8\ta\tidle\t5\n",
    );
    check(&["--replay-tsv"], script, 0, expected);
    check(&["--replay-tsv"], script, 0, expected);
}

#[test]
fn replay_rejects_invalid_input_without_partial_output() {
    check(
        &["--replay-tsv"],
        "0 send a first\n-1 step a\n",
        2,
        "invalid tick",
    );
}

#[test]
fn replay_rejects_output_larger_than_reader_limit() {
    check(
        &["--replay-tsv"],
        &"0 step a\n".repeat(100_000),
        2,
        "replay trace exceeds 1048576 bytes",
    );
}

#[test]
fn replay_rejects_extra_options() {
    check(
        &["--replay-tsv", "--replay-tsv"],
        "",
        2,
        "unexpected arguments",
    );
}

#[test]
fn replay_empty_script_emits_empty_trace() {
    check(&["--replay-tsv"], "# comment\n\n", 0, "");
}
