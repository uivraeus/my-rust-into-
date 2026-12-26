use std::process::Command;

#[test]
fn reports_word_frequencies_as_json() {
    let output = Command::new(env!("CARGO_BIN_EXE_word-lab"))
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/sample.txt"))
        .output()
        .expect("run word-lab");
    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("valid JSON");
    assert_eq!(report["total_words"], 9);
    assert_eq!(report["unique_words"], 7);
    assert_eq!(report["longest_token"], "approachable.");
    assert_eq!(report["counts"]["rust"], 2);
}

#[test]
fn rejects_missing_and_extra_arguments() {
    for args in [vec![], vec!["sample.txt", "extra"]] {
        let output = Command::new(env!("CARGO_BIN_EXE_word-lab"))
            .args(args)
            .output()
            .expect("run word-lab");
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("usage: word-lab"));
    }
}

#[test]
fn reports_file_errors() {
    let output = Command::new(env!("CARGO_BIN_EXE_word-lab"))
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/Cargo.toml/not-a-file"
        ))
        .output()
        .expect("run word-lab");
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
}
