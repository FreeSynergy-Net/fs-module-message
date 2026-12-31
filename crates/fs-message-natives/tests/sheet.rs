//! The sheet of the module (`commands.toml`) names the module, its four kinds and the natives of the note.
//!
//! Pattern: Test Kit over data: the sheet is read as TOML, nothing generated is committed.

use std::path::Path;

fn sheet() -> toml::Table {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../commands.toml");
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
fn the_sheet_has_the_eight_kinds() {
    let sheet = sheet();
    let kinds = sheet["kinds"].as_array().expect("kinds");
    let mut names: Vec<&str> = kinds
        .iter()
        .map(|k| k["kind"].as_str().expect("key"))
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "conversations",
            "memberships",
            "mentions",
            "messages",
            "pins",
            "reactions",
            "read-marks",
            "saved-messages"
        ]
    );
}

#[test]
fn the_owned_and_derived_kinds_have_no_write_words_of_their_own() {
    let sheet = sheet();
    for k in sheet["kinds"].as_array().expect("kinds") {
        let key = k["kind"].as_str().expect("key");
        if [
            "memberships",
            "read-marks",
            "reactions",
            "mentions",
            "pins",
            "saved-messages",
        ]
        .contains(&key)
        {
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
            "message.edit",
            "message.forward",
            "message.mark-read",
            "message.mark-unread",
            "message.pin",
            "message.react",
            "message.save",
            "message.send",
            "message.send-many",
            "message.unpin",
            "message.unreact",
            "message.unsave",
        ]
    );
}

/// The body of a message is written only by `message.send` and `message.edit` (the author rule lives in the native): the field is
/// read-only for the generic words, and the kind serves no generic update, so the author rule cannot be bypassed.
#[test]
fn the_body_of_a_message_is_read_only_and_the_kind_serves_no_generic_update() {
    let sheet = sheet();
    let kinds = sheet["kinds"].as_array().expect("kinds");
    let messages = kinds
        .iter()
        .find(|k| k["kind"].as_str() == Some("messages"))
        .expect("the messages kind");
    let body = messages["field"]
        .as_array()
        .expect("fields")
        .iter()
        .find(|f| f["name"].as_str() == Some("body"))
        .expect("the body field");
    assert_eq!(body["read_only"].as_bool(), Some(true));
    let sets: Vec<&str> = messages["sets"]
        .as_array()
        .expect("sets")
        .iter()
        .map(|s| s["set"].as_str().expect("set"))
        .collect();
    assert_eq!(sets, ["records.trash"], "no generic update or create");
}

// ---- the forms and the sample set of the sheet ----

fn sheet_file(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The field names of the kind `object` in the sheet.
fn fields_of(object: &str) -> Vec<String> {
    let sheet = sheet();
    let kind = sheet["kinds"]
        .as_array()
        .expect("kinds")
        .iter()
        .find(|k| k["object"].as_str() == Some(object))
        .unwrap_or_else(|| panic!("no kind {object}"));
    kind["field"]
        .as_array()
        .expect("fields")
        .iter()
        .map(|f| f["name"].as_str().expect("name").to_owned())
        .collect()
}

#[test]
fn the_forms_are_the_released_ones_over_the_kinds_of_the_sheet() {
    let forms: serde_json::Value =
        serde_json::from_str(&sheet_file("catalog/forms.json")).expect("forms.json is JSON");
    let forms = forms.as_array().expect("a list of forms");
    let types: Vec<&str> = forms
        .iter()
        .map(|f| f["type"].as_str().expect("type"))
        .collect();
    assert_eq!(
        types,
        ["Conversation", "Message"],
        "the list of conversations and the thread"
    );
    for form in forms {
        // no form name is invented: only the released `rows` is used (a `thread` form is a card for the forms kernel)
        assert_eq!(form["name"], "rows");
        assert_eq!(form["version"], "1.0.0");
        let object = form["type"].as_str().expect("type");
        let known = fields_of(object);
        for column in form["map"]["columns"].as_array().expect("columns") {
            let column = column.as_str().expect("column");
            assert!(
                known.iter().any(|k| k == column),
                "{object}: column {column} is no field"
            );
        }
        let label = form["map"]["label"].as_str().expect("label");
        assert!(
            known.iter().any(|k| k == label),
            "{object}: label {label} is no field"
        );
        for name in form["fields"].as_object().expect("fields").keys() {
            assert!(
                known.iter().any(|k| k == name),
                "{object}: form field {name} is no field"
            );
        }
    }
}

#[test]
fn every_label_of_the_sheet_has_its_english_text() {
    let texts = sheet_file("texts/en.mf2");
    let keys: Vec<&str> = texts
        .lines()
        .filter_map(|l| l.split_once(" = ").map(|(k, _)| k.trim()))
        .collect();
    let source = sheet_file("commands.toml");
    for line in source.lines() {
        for part in line.split("label = \"").skip(1) {
            let label = part.split('"').next().expect("a label");
            assert!(
                keys.contains(&label),
                "label {label} has no text in texts/en.mf2"
            );
        }
    }
}

#[test]
fn the_sample_set_is_invented_labelled_and_consistent() {
    let text = sheet_file("samples.toml");
    let sample: toml::Table = text.parse().expect("samples.toml is TOML");
    assert_eq!(sample["source"].as_str(), Some("message.sample"));
    assert!(
        text.lines().take(6).any(|l| l.contains("fictional")),
        "the file says at its top that every person and text is invented"
    );
    let conversations = sample["conversations"].as_array().expect("conversations");
    let messages = sample["messages"].as_array().expect("messages");
    let memberships = sample["memberships"].as_array().expect("memberships");
    assert!(conversations.len() >= 2 && messages.len() >= 4);
    for m in messages {
        let context = m["context"].as_str().expect("context");
        assert!(
            conversations
                .iter()
                .any(|c| c["id"].as_str() == Some(context)),
            "message {} names a conversation that is not in the set",
            m["id"]
        );
        let author = m["author"].as_str().expect("author");
        assert!(
            memberships.iter().any(|s| {
                s["conversation"].as_str() == Some(context) && s["person"].as_str() == Some(author)
            }),
            "the author of {} is not a participant of its conversation",
            m["id"]
        );
        assert_eq!(
            m["aiMarked"].as_bool(),
            Some(false),
            "slice 1: no AI messages in the sample"
        );
    }
    // sample people are ids that exist nowhere else
    for s in memberships {
        assert!(
            s["person"]
                .as_str()
                .expect("person")
                .starts_with("urn:uuid:")
        );
    }
}

#[test]
fn every_kind_says_who_sees_it_and_bars_the_ai_in_slice_one() {
    let sheet = sheet();
    for kind in sheet["kinds"].as_array().expect("kinds") {
        let name = kind["kind"].as_str().expect("key");
        assert_eq!(kind["ai_access"].as_str(), Some("no"), "{name}: ai_access");
        let sees = kind["sees"]
            .as_array()
            .unwrap_or_else(|| panic!("{name}: sees"));
        assert!(
            !sees.is_empty(),
            "{name}: a kind with no sees is owner only"
        );
    }
}
