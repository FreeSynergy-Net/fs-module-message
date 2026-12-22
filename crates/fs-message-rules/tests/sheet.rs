//! The sheet of the module (`sheet/commands.toml`) names the module, its four kinds and the five natives of the note.
//!
//! Pattern: Test Kit over data: the sheet is read as TOML, nothing generated is committed.

use std::path::Path;

fn sheet() -> toml::Table {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sheet/commands.toml");
    std::fs::read_to_string(path)
        .expect("the sheet is there")
        .parse()
        .expect("the sheet is TOML")
}

#[test]
fn the_sheet_names_the_module() {
    assert_eq!(sheet()["module"].as_str(), Some("message"));
}

#[test]
fn the_sheet_has_the_four_kinds() {
    let sheet = sheet();
    let kinds = sheet["kinds"].as_array().expect("kinds");
    let mut names: Vec<&str> = kinds
        .iter()
        .map(|k| k["kind"].as_str().expect("key"))
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        ["conversations", "memberships", "messages", "read-marks"]
    );
}

#[test]
fn the_owned_and_derived_kinds_have_no_write_words_of_their_own() {
    let sheet = sheet();
    for k in sheet["kinds"].as_array().expect("kinds") {
        let key = k["kind"].as_str().expect("key");
        if key == "memberships" || key == "read-marks" {
            let sets = k.get("sets").and_then(toml::Value::as_array);
            assert!(
                sets.is_none_or(Vec::is_empty),
                "{key} must not join write words"
            );
        }
    }
}

#[test]
fn the_words_are_the_natives_of_the_note() {
    let sheet = sheet();
    let mut words: Vec<&str> = sheet["commands"]
        .as_array()
        .expect("commands")
        .iter()
        .map(|w| w["capability"].as_str().expect("capability"))
        .collect();
    words.sort_unstable();
    assert_eq!(
        words,
        [
            "conversation.add-participant",
            "conversation.create",
            "conversation.remove-participant",
            "message.mark-read",
            "message.send",
        ]
    );
}
