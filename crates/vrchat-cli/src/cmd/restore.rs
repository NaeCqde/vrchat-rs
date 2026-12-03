//! `vrchat-toolkit restore`: one command that turns a bundle into something a Unity project opens.
//!
//! It is `vrchat-toolkit package` with the defaults a person who just wants the avatar in Unity
//! needs: the `.unitypackage` and the project tree are named after the bundle and written
//! next to the working directory, and the tables of shader and script GUIDs that ship with
//! the crate are used, so no map has to be passed by hand.
//!
//! The names the tables could not resolve are printed at the end: those are the parts a
//! Unity project will show as missing, and the list is what a caller needs to extend a map.

use crate::cli::Out;
use crate::cmd::package;
use crate::error::Result;
use crate::input::Source;
use crate::output::{Lines, Payload};
use std::path::{Path, PathBuf};

/// Arguments of `vrchat-toolkit restore`.
pub struct Args<'a> {
    /// The bundle (`-` = stdin).
    pub bundle: &'a Source,
    /// The `.unitypackage` to write; absent writes `<bundle name>.unitypackage`.
    pub out: Option<&'a Out>,
    /// Where the project tree goes; absent writes `<bundle name>/`.
    pub assets_dir: Option<&'a Path>,
    /// JSON map layered over the shipped table (`-` = stdin).
    pub shader_map: Option<&'a Source>,
    /// JSON map layered over the shipped table (`-` = stdin).
    pub script_map: Option<&'a Source>,
}

/// The bundle's name, used for the default file and directory names.
fn stem(src: &Source) -> String {
    if src.label() == "-" {
        return "bundle".to_owned();
    }
    Path::new(src.label())
        .file_stem()
        .map_or_else(|| "bundle".to_owned(), |s| s.to_string_lossy().into_owned())
}

/// The default output: `<name>.unitypackage` and the project tree in `<name>/`.
fn defaults(src: &Source) -> (Out, PathBuf) {
    let stem = stem(src);
    (
        Out::File(PathBuf::from(format!("{stem}.unitypackage"))),
        PathBuf::from(stem),
    )
}

/// The names a Unity project still cannot resolve, one line each.
fn unresolved(report: &serde_json::Value, lines: &mut Lines) -> (usize, usize) {
    let list = |key: &str| -> Vec<&serde_json::Value> {
        report["unresolved"][key]
            .as_array()
            .map(|a| a.iter().collect())
            .unwrap_or_default()
    };
    let shaders = list("missingShader");
    let scripts = list("unresolvedScript");
    if shaders.is_empty() && scripts.is_empty() {
        lines.add(format_args!(
            "every shader and script name resolved: a Unity project will find them all"
        ));
        return (0, 0);
    }
    lines.add(format_args!(
        "{} shader name(s) and {} script name(s) are not in the tables; a Unity project will show them as missing:",
        shaders.len(),
        scripts.len()
    ));
    for s in &shaders {
        lines.add(format_args!(
            "  shader {} ({} reference(s))",
            s["shader"].as_str().unwrap_or("?"),
            s["count"].as_u64().unwrap_or(0)
        ));
    }
    for s in &scripts {
        let ns = s["namespace"].as_str().unwrap_or("");
        let class = s["class"].as_str().unwrap_or("?");
        lines.add(format_args!(
            "  script {}{} ({} reference(s))",
            if ns.is_empty() {
                String::new()
            } else {
                format!("{ns}.")
            },
            class,
            s["count"].as_u64().unwrap_or(0)
        ));
    }
    lines.add(format_args!(
        "pass --shader-map / --script-map to add them (the format is in README.md)"
    ));
    (shaders.len(), scripts.len())
}

/// Write the `.unitypackage` and the project tree for a bundle.
pub async fn run(a: &Args<'_>) -> Result<Payload> {
    let (default_out, default_dir) = defaults(a.bundle);
    let out = a.out.map_or(default_out, Clone::clone);
    let dir = a.assets_dir.map_or(default_dir, Path::to_path_buf);
    let args = package::Args {
        bundle: a.bundle,
        out: &out,
        assets_dir: Some(&dir),
        shader_map: a.shader_map,
        script_map: a.script_map,
    };
    let mut payload = package::run(&args).await?;

    let mut lines = Lines::new();
    lines.add(format_args!(
        "restored {}: open {} as a project folder, or drop the .unitypackage into Unity",
        stem(a.bundle),
        dir.display()
    ));
    let (shaders, scripts) = unresolved(&payload.json, &mut lines);
    payload.json["restore"] = serde_json::json!({
        "projectDir": dir.display().to_string(),
        "unresolvedShaders": shaders,
        "unresolvedScripts": scripts,
    });
    // The package report goes out first; this summary and the missing names follow it.
    payload.report.push_str(&lines.into_string());
    Ok(payload)
}
