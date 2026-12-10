use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn cli_raw_byte_protocol_and_tape_snapshot() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let directory = std::env::temp_dir().join(format!("bfvm-cli-{}-{nonce}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let source = directory.join("test.bf");
    let snapshot = directory.join("state");
    fs::write(&source, b",.>,.<").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_bfvm"))
        .args(["--raw", "--cells", "2", "--state"])
        .arg(&snapshot)
        .args(["--metrics", "--frame-end", "ff"])
        .arg(&source)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(&[255]).unwrap();
    let result = child.wait_with_output().unwrap();
    let state = fs::read(snapshot).unwrap();
    fs::remove_file(source).unwrap();
    fs::remove_file(directory.join("state")).unwrap();
    fs::remove_dir(directory).unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, [255, 0]);
    assert_eq!(&state[..8], &[0; 8]);
    assert_eq!(&state[8..], &[255, 0]);
    assert!(String::from_utf8(result.stderr)
        .unwrap()
        .contains("source_steps=6"));
}

#[test]
fn cli_live_presents_while_stdin_remains_open() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../realtime.bf");
    let mut child = Command::new(env!("CARGO_BIN_EXE_bfvm"))
        .args(["--live", "--raw", "--metrics"])
        .arg(source)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut commands = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut first_line = Vec::new();
    stdout.read_until(b'\n', &mut first_line).unwrap();
    assert_eq!(first_line, b"\x0cBFDOOM\n");
    commands.write_all(b"quit\n").unwrap();
    drop(commands);
    let mut output = Vec::new();
    stdout.read_to_end(&mut output).unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    assert!(String::from_utf8(result.stderr)
        .unwrap()
        .contains("live_frames="));
}
