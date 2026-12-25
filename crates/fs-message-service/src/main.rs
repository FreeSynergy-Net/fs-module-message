//! The program `fs-message-service`: the composition root of the message module as a process of its own.
//!
//! Pattern: Composition Root - one call. Everything from the process (the words, the owner source of the installation, the exit code)
//! is taken here; the library hands the generic host its natives.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use fs_kernel_service_shell::{Words, installation_source, serve_late};
use fs_message_service::{MODULE, MessageNatives};
use fs_object_host::{HostService, MODULES_DIR};

/// `--modules DIR` (the folder of the installed modules, default the system one) and the words without it.
fn own_of(args: Vec<std::ffi::OsString>) -> Option<(PathBuf, Words)> {
    let mut modules = PathBuf::from(MODULES_DIR);
    let mut rest = Vec::new();
    let mut words = args.into_iter();
    while let Some(word) = words.next() {
        if word == "--modules" {
            modules = words.next().map(PathBuf::from)?;
        } else {
            rest.push(word);
        }
    }
    Some((modules, rest.into_iter().collect()))
}

fn main() -> ExitCode {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let Some((modules, words)) = own_of(args) else {
        eprintln!("fs-message-service: --modules needs a folder");
        return ExitCode::from(2);
    };
    let running = std::env::current_exe().unwrap_or_default();
    let service = match HostService::new(MODULE, modules) {
        Ok(service) => service.with_natives(Arc::new(MessageNatives)),
        Err(why) => {
            eprintln!("fs-message-service: {why}");
            return ExitCode::from(2);
        }
    };
    serve_late(
        service,
        words,
        installation_source(&running),
        std::io::stderr(),
    )
}
