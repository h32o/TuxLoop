use std::process::Command;
use tuxloop::build_version::VERSION;

#[test]
fn build_version_matches_date_and_prototype_shape() {
    let date = VERSION
        .strip_prefix('v')
        .and_then(|value| value.strip_suffix(" prototype"))
        .expect("version must have the vYYYY.MM.DD prototype shape");
    assert_eq!(VERSION, format!("v{date} prototype"));

    let bytes = date.as_bytes();
    assert_eq!(bytes.len(), 10);
    assert_eq!(bytes[4], b'.');
    assert_eq!(bytes[7], b'.');
    for (index, byte) in bytes.iter().enumerate() {
        if index != 4 && index != 7 {
            assert!(byte.is_ascii_digit(), "unexpected date byte at {index}");
        }
    }
}

#[test]
fn cli_version_matches_app_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_tuxloop"))
        .arg("--version")
        .output()
        .expect("run tuxloop --version");
    assert!(output.status.success(), "tuxloop --version failed: {output:?}");
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), VERSION);
}
