//! The catalog the crate carries is the sheet's catalog: it names the module and its four kinds, and no owned part has write words of its own.
use serde_json::Value;

fn catalog() -> Value {
    serde_json::from_str(fs_module_message::CATALOG).expect("the catalog is JSON")
}

#[test]
fn the_catalog_names_the_module_and_its_kinds() {
    let c = catalog();
    assert_eq!(c["module"], "message");
    let kinds: Vec<&str> = c["kinds"]
        .as_array()
        .expect("kinds")
        .iter()
        .map(|k| k["kind"].as_str().expect("kind"))
        .collect();
    assert_eq!(
        kinds,
        ["conversations", "memberships", "messages", "read-marks"]
    );
}

#[test]
fn the_owned_and_derived_kinds_have_no_write_words_of_their_own() {
    let c = catalog();
    for k in c["kinds"].as_array().expect("kinds") {
        if k["kind"] == "memberships" || k["kind"] == "read-marks" {
            assert!(
                k["sets"].as_array().is_none_or(Vec::is_empty),
                "{} must not join write words",
                k["kind"]
            );
        }
    }
}

#[test]
fn the_words_are_the_natives_of_the_note() {
    let c = catalog();
    let mut words: Vec<&str> = c["commands"]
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
            "message.send"
        ]
    );
}

#[test]
fn the_crate_copy_is_the_generated_catalog() {
    let generated = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../catalog/commands.json"
    ))
    .expect("the generated catalog");
    assert_eq!(
        fs_module_message::CATALOG,
        generated,
        "run `fs-blueprint commands` and copy catalog/commands.json to crates/fs-module-message/data/"
    );
}
