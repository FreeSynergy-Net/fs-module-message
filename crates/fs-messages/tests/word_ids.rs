//! Every sentence id of the encryption explanation has an English default and a German translation as data.

use fs_messages::words::{ALL_REMEDIES, ALL_WHY_NOT, remedy_id, why_not_id};
use std::path::Path;

fn keys_of(file: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(file);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .lines()
        .filter_map(|l| l.split_once(" = "))
        .filter(|(k, v)| !k.starts_with('#') && !v.trim().is_empty())
        .map(|(k, _)| k.trim().to_owned())
        .collect()
}

fn ids() -> Vec<&'static str> {
    let mut ids: Vec<&'static str> = ALL_WHY_NOT.iter().map(|w| why_not_id(*w)).collect();
    ids.extend(ALL_REMEDIES.iter().map(|r| remedy_id(*r)));
    ids
}

#[test]
fn the_ids_are_distinct() {
    let mut ids = ids();
    ids.sort_unstable();
    let before = ids.len();
    ids.dedup();
    assert_eq!(before, ids.len(), "two sentences share one id");
}

#[test]
fn every_id_has_its_english_and_its_german_text() {
    for file in ["texts/en.mf2", "texts/de.mf2"] {
        let keys = keys_of(file);
        for id in ids() {
            assert!(keys.iter().any(|k| k == id), "{id} has no text in {file}");
        }
    }
}

#[test]
fn the_german_file_holds_no_key_the_english_file_lacks() {
    let en = keys_of("texts/en.mf2");
    for key in keys_of("texts/de.mf2") {
        assert!(en.contains(&key), "{key} is in de.mf2 but not in en.mf2");
    }
}
