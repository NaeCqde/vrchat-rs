//! `vrchat-toolkit map`: collect the shader and script tables from a project folder, a
//! `.unitypackage` or a `.zip`.
//!
//! The scanning is [`vrchat_toolkit_restore::map`]; what differs from `unity-asset map` is where
//! the tables start: the shipped tables plus VRChat's own rows (the SDK scripts and the
//! `VRChat/*` shaders).

use crate::error::{Classify, Error, Kind, Result};
use crate::output::Payload;
use serde_json::json;
use std::path::{Path, PathBuf};
use vrchat_toolkit_restore::map::{self, Builder};
use vrchat_toolkit_restore::RefMap;
use vrchat_toolkit_restore::{scripts, shaders};

/// The tables the command starts from: the given files, else the shipped VRChat tables.
fn bases(shader_map: Option<&Path>, script_map: Option<&Path>) -> Result<(RefMap, RefMap)> {
    let read = |path: &Path| {
        std::fs::read_to_string(path)
            .with_context_string(path)
            .input()
    };
    let shader_table = match shader_map {
        Some(path) => RefMap::from_json(&read(path)?, vrchat_toolkit_restore::maps::SHADER_FILE_ID)
            .map_err(|e| Error::new(Kind::Input, e))?,
        None => shaders().input()?,
    };
    let script_table = match script_map {
        Some(path) => RefMap::from_json(&read(path)?, vrchat_toolkit_restore::maps::SCRIPT_FILE_ID)
            .map_err(|e| Error::new(Kind::Input, e))?,
        None => scripts().input()?,
    };
    Ok((shader_table, script_table))
}

/// Append the path to a read failure, so the message names the file.
trait WithPath {
    fn with_context_string(self, path: &Path) -> std::result::Result<String, anyhow::Error>;
}

impl WithPath for std::io::Result<String> {
    fn with_context_string(self, path: &Path) -> std::result::Result<String, anyhow::Error> {
        self.map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))
    }
}

/// Run `map` over `inputs` and write the two tables into `out`.
#[allow(clippy::too_many_arguments)]
pub async fn run(
    inputs: &[PathBuf],
    out: Option<&Path>,
    shader_map: Option<&Path>,
    script_map: Option<&Path>,
    stdin_package: Option<&[u8]>,
) -> Result<Payload> {
    if inputs.is_empty() && stdin_package.is_none() {
        return Err(Error::usage(
            "map needs at least one input",
            "pass a project folder, a .unitypackage or a .zip",
        ));
    }
    let dir = out.unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir).input()?;
    let (shader_base, script_base) = bases(shader_map, script_map)?;

    let mut builder = Builder::new().with_base(Some(&shader_base), Some(&script_base));
    for input in inputs {
        builder.scan(input).input()?;
    }
    if let Some(bytes) = stdin_package {
        builder.scan_bytes(bytes, "-").input()?;
    }
    let built = builder.finish();

    let shader_text = map::to_text(&built.shaders);
    let script_text = map::to_text(&built.scripts);
    let shader_path = dir.join("shader-map.json");
    let script_path = dir.join("script-map.json");
    std::fs::write(&shader_path, &shader_text).write()?;
    std::fs::write(&script_path, &script_text).write()?;

    let mut report = String::new();
    for input in &built.inputs {
        report.push_str(&format!(
            "{} ({}): {} shader, {} script\n",
            input.path, input.kind, input.shaders, input.scripts
        ));
    }
    if built.without_meta > 0 {
        report.push_str(&format!("{} files with no .meta\n", built.without_meta));
    }
    if built.unnamed > 0 {
        report.push_str(&format!("{} files with no name to take\n", built.unnamed));
    }
    if built.bad_guid > 0 {
        report.push_str(&format!(
            "{} .meta files with a GUID that is not one\n",
            built.bad_guid
        ));
    }
    if built.conflicts > 0 {
        report.push_str(&format!(
            "{} names seen with a different GUID (the first kept)\n",
            built.conflicts
        ));
    }

    let text = format!(
        "wrote {} ({} entries)\nwrote {} ({} entries)",
        shader_path.display(),
        built.shaders.len(),
        script_path.display(),
        built.scripts.len()
    );
    Ok(Payload {
        json: json!({
            "shaderMap": {
                "path": shader_path.display().to_string(),
                "bytes": shader_text.len(),
                "count": built.shaders.len(),
            },
            "scriptMap": {
                "path": script_path.display().to_string(),
                "bytes": script_text.len(),
                "count": built.scripts.len(),
            },
            "inputs": built
                .inputs
                .iter()
                .map(|i| json!({
                    "path": i.path,
                    "kind": i.kind,
                    "shaders": i.shaders,
                    "scripts": i.scripts,
                }))
                .collect::<Vec<_>>(),
            "withoutMeta": built.without_meta,
            "unnamed": built.unnamed,
            "conflicts": built.conflicts,
            "badGuid": built.bad_guid,
        }),
        text,
        report,
        payload: None,
    })
}
