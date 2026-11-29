//! Command-line coverage for exporting complete status occurrences.

use std::io::Write;
use std::process::{Command, Output};

use serde_json::{Value, json};

const FIRST_DIGEST: &str = "AAACL3SP57UDUZWUNKYLBS5GRVVO57JF";
const SECOND_DIGEST: &str = "AAA7WWHWJB6AP4HLEMQBVJQP6QSDQV4Q";

fn status(id: u64, username: &str) -> Value {
    let mut value: Value = serde_json::from_str(include_str!(
        "../../../crates/core/tests/data/wbm/snapshots/AAACL3SP57UDUZWUNKYLBS5GRVVO57JF"
    ))
    .unwrap();
    value["id"] = json!(id.to_string());
    value["account"]["id"] = json!((id + 100).to_string());
    value["account"]["username"] = json!(username);
    for field in ["quote", "in_reply_to", "reblog"] {
        value[field] = Value::Null;
    }
    value
}

fn run(lines: &[Value]) -> Output {
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut encoder = zstd::Encoder::new(file.as_file(), 0).unwrap();
    for line in lines {
        writeln!(encoder, "{line}").unwrap();
    }
    encoder.finish().unwrap();

    Command::new(env!("CARGO_BIN_EXE_archivindex-truthsocial-wbm"))
        .args(["statuses", "--input"])
        .arg(file.path())
        .output()
        .unwrap()
}

/// Every embedded object keeps its snapshot digest and its own author. Bare reply and quote IDs
/// must not create rows, and repeated sightings must survive both within and across snapshots.
#[test]
fn exports_single_array_and_nested_statuses() {
    let mut root = status(1, "root");
    let mut quote = status(2, "quote");
    let mut reply = status(3, "reply");
    let reblog = status(4, "reblog");
    let escaped = status(5, "comma,quote\"and\nnewline");
    reply["reblog"] = reblog.clone();
    quote["in_reply_to"] = reply;
    root["quote"] = quote;
    root["in_reply_to"] = escaped;
    root["reblog"] = reblog.clone();
    root["quote_id"] = json!("900");
    root["in_reply_to_id"] = json!("901");
    root["in_reply_to_account_id"] = json!("902");

    let output = run(&[
        json!({"digest": FIRST_DIGEST, "content": root}),
        json!({"digest": SECOND_DIGEST, "content": [reblog.clone(), reblog]}),
    ]);
    assert!(output.status.success(), "{output:?}");

    let mut reader = csv::Reader::from_reader(output.stdout.as_slice());
    assert_eq!(
        reader.headers().unwrap(),
        &["digest", "user_id", "screen_name", "status_id"][..]
    );
    let rows = reader.records().collect::<Result<Vec<_>, _>>().unwrap();
    let expected = [
        [FIRST_DIGEST, "101", "root", "1"],
        [FIRST_DIGEST, "102", "quote", "2"],
        [FIRST_DIGEST, "103", "reply", "3"],
        [FIRST_DIGEST, "104", "reblog", "4"],
        [FIRST_DIGEST, "105", "comma,quote\"and\nnewline", "5"],
        [FIRST_DIGEST, "104", "reblog", "4"],
        [SECOND_DIGEST, "104", "reblog", "4"],
        [SECOND_DIGEST, "104", "reblog", "4"],
    ];
    assert_eq!(rows.len(), expected.len());
    for (row, expected) in rows.iter().zip(expected) {
        assert_eq!(row, &expected[..]);
    }
}

/// Accounts, error responses, and incomplete objects produce no rows; later valid captures
/// still appear. Unrecognized bodies emit warnings on stderr, and even an export with no statuses
/// has a CSV header.
#[test]
fn skips_non_status_bodies_and_incomplete_statuses() {
    let account = status(1, "account")["account"].clone();
    let mut lines = vec![
        json!({"digest": FIRST_DIGEST, "content": account}),
        json!({"digest": FIRST_DIGEST, "content": {"error": "record not found"}}),
        json!({"digest": FIRST_DIGEST, "content": {"id": "1"}}),
        json!({"digest": FIRST_DIGEST, "content": []}),
    ];
    let empty = run(&lines);
    assert!(empty.status.success(), "{empty:?}");
    assert_eq!(empty.stdout, b"digest,user_id,screen_name,status_id\n");
    let stderr = String::from_utf8(empty.stderr).unwrap();
    assert_eq!(
        stderr
            .matches(&format!(
                "Snapshot {FIRST_DIGEST} holds neither statuses nor an account"
            ))
            .count(),
        2,
        "{stderr}"
    );

    lines.push(json!({"digest": SECOND_DIGEST, "content": status(2, "later")}));
    let output = run(&lines);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("digest,user_id,screen_name,status_id\n{SECOND_DIGEST},102,later,2\n")
    );
}

/// A malformed snapshot envelope is a fatal input error, not an empty successful export.
#[test]
fn rejects_malformed_snapshot() {
    let output = run(&[json!({"digest": "invalid", "content": status(1, "root")})]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("snapshot")
    );
}
