//! Fetches the dictionaries of the other projects, as `qlover plugin fetch` does, with the optional
//! ones.

use std::{fs, path::Path};

use qlover::config::plugin::PluginCommand;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let plugin = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let file: toml::Table = toml::from_str(&fs::read_to_string(plugin.join("plugin.toml"))?)?;
    let sources = file["sources"].as_table().into_iter().flatten();
    let sources = sources.map(|(name, _)| name.clone()).collect();
    PluginCommand::Fetch { plugin, sources }.run()?;
    Ok(())
}
