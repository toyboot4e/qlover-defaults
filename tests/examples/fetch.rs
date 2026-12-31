//! Fetches the dictionaries of the other projects, as `qlover plugin fetch` does.

use std::path::Path;

use qlover::config::plugin::{InstallError, PluginCommand};

fn main() -> Result<(), InstallError> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    PluginCommand::Fetch(root).run()
}
