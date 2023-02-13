use std::io::Write;
use std::process::{Command, Output, Stdio};
fn route(command: &str, input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_route-letter"))
        .arg(command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}
#[test]
fn city_walk() {
    let input = include_str!("../examples/block.txt");
    assert_eq!(
        route("map", input).stdout,
        include_bytes!("../examples/block.svg")
    );
    assert_eq!(
        route("legs", input).stdout,
        include_bytes!("../examples/legs.tsv")
    );
    let trace = route("trace", input);
    assert!(trace.status.success());
    assert!(String::from_utf8(trace.stdout)
        .unwrap()
        .contains("first return (2, 2) at step 64, first seen at 40, loop 24 blocks"));
}
#[test]
fn zero_extent() {
    let map = route("map", "L0");
    assert!(map.status.success());
    let svg = String::from_utf8(map.stdout).unwrap();
    assert!(!svg.contains("NaN"));
    assert!(!svg.contains("inf"));
    assert!(!svg.contains("bf4a1f"));
}
#[test]
fn bad_input() {
    let output = route("legs", "R2,Lnope");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr).unwrap().contains("turn 2"));
}
