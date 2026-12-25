//! The message module through the generic host service: the sheet and the natives come up together, the five words have handlers.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use fs_kernel_service_shell::ServiceStart as _;
use fs_message_natives::WORDS;
use fs_message_service::{MODULE, MessageNatives};
use fs_object_host::HostService;

/// A folder `<tmp>/message/catalog/commands.json` made from the catalog of this repository (the place a checkout service reads).
fn modules_dir(tag: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(tag);
    let catalog = root.join(MODULE).join("catalog");
    std::fs::create_dir_all(&catalog).expect("a folder");
    for file in ["commands.json", "forms.json"] {
        std::fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../catalog")
                .join(file),
            catalog.join(file),
        )
        .expect("the catalog of this repository");
    }
    root
}

#[test]
fn the_five_words_are_served_through_the_host_service() {
    let service = HostService::for_checkout(MODULE, modules_dir("served"))
        .expect("the sheet is readable")
        .with_natives(Arc::new(MessageNatives));
    let (host, _owner) = service.sample().expect("the host starts with its natives");
    for (key, _, _) in WORDS {
        assert!(
            fs_rpc::handled::Parts::handlers(&host).get(key).is_some(),
            "{key} has a handler"
        );
    }
}
