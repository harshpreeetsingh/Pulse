use std::process::{Command, Stdio};
#[test]
fn closed_reader_stops_live_monitor() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_pulse"))
        .arg("live")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    assert!(child.wait().unwrap().success());
}
