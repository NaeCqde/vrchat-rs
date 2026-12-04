//! `vrchat-toolkit restore`: write a bundle as a `.unitypackage`, and with `--assets-dir` as a project tree.

use crate::cli::Out;
use crate::error::{Classify, Result};
use crate::input::Source;
use crate::output::human_size;
use crate::output::{Lines, Payload};
use anyhow::Context;
use serde_json::json;
use std::path::Path;
use unity_asset_io::sha256::sha256_hex;
use unity_asset_io::Bundle;
use unity_asset_package::Package;
use vrchat_toolkit_restore::{Options, RefMap};

/// Arguments of `vrchat-toolkit restore`.
pub struct Args<'a> {
    pub bundle: &'a Source,
    pub out: &'a Out,
    pub assets_dir: Option<&'a Path>,
    pub shader_map: Option<&'a Source>,
    pub script_map: Option<&'a Source>,
}

/// Fixed file id of a `.shader` main object.
const SHADER_FILE_ID: i64 = 4_800_000;
/// Fixed file id of a `.cs` (MonoScript) main object.
const SCRIPT_FILE_ID: i64 = 11_500_000;

/// A name taken from the bundle, made safe for a terminal.
///
/// Shader, assembly, namespace and class names are attacker-controlled (they come from the
/// bundle), so a name holding control characters could otherwise rewrite the surrounding
/// lines with ANSI escapes or carriage returns. Every control character is escaped; the rest
/// of the text, including non-ASCII, is kept as it is.
fn printable(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c.is_control() {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
    out
}

/// File and byte count of a written project tree.
struct ProjectStats {
    files: usize,
    bytes: u64,
}

/// The bundle name used for the asset paths inside the package.
///
/// A bundle read from stdin has no file name, so it is called `bundle`.
fn bundle_name(src: &Source) -> String {
    if src.label() == "-" {
        return "bundle".to_owned();
    }
    Path::new(src.label())
        .file_stem()
        .map_or_else(|| "bundle".to_owned(), |s| s.to_string_lossy().into_owned())
}

/// Read a reference map (`--shader-map`, `--script-map`).
fn ref_map(src: &Source, file_id: i64) -> Result<RefMap> {
    let text = std::str::from_utf8(&src.bytes)
        .with_context(|| format!("reading {}", src.label()))
        .input()?;
    RefMap::from_json(text, file_id)
        .with_context(|| src.label().to_owned())
        .input()
}

/// Export a bundle as a `.unitypackage`.
pub async fn run(a: &Args<'_>) -> Result<Payload> {
    let bundle = Bundle::from_bytes(&a.bundle.bytes)
        .with_context(|| format!("parsing bundle {}", a.bundle.label()))
        .input()?;
    let name = bundle_name(a.bundle);
    // The tables `vrchat-toolkit-restore` builds: `unity-asset-restore`'s own, with VRChat's rows (the SDK's
    // scripts and the `VRChat/*` shaders) merged over them. A map given on the command line is
    // layered over those.
    let mut shaders = vrchat_toolkit_restore::shaders()?;
    let mut scripts = vrchat_toolkit_restore::scripts()?;
    if let Some(m) = a.shader_map {
        shaders.extend(ref_map(m, SHADER_FILE_ID)?);
    }
    if let Some(m) = a.script_map {
        scripts.extend(ref_map(m, SCRIPT_FILE_ID)?);
    }
    let opts = Options { shaders, scripts };
    let exported = vrchat_toolkit_restore::export(&bundle, &name, &opts).input()?;
    let bytes = exported.package.to_bytes().write()?;
    let path = match a.out {
        Out::File(p) => {
            tokio::fs::write(p, &bytes)
                .await
                .with_context(|| format!("writing {}", p.display()))
                .write()?;
            p.display().to_string()
        }
        Out::Stdout => "-".to_owned(),
    };
    let project = match a.assets_dir {
        Some(dir) => Some((dir, write_assets_dir(&exported.package, dir).await?)),
        None => None,
    };
    let report = &exported.report;

    let mut doc = report.to_json();
    doc["archive"] = json!({
        "path": path,
        "bytes": bytes.len(),
        "entries": exported.package.len(),
        "sha256": sha256_hex(&bytes),
    });
    if let Some((dir, stats)) = &project {
        doc["projectDir"] = json!({
            "path": dir.display().to_string(),
            "files": stats.files,
            "bytes": stats.bytes,
        });
    }

    let (total, in_prefab, as_asset, rejected) = report.totals();
    let mut lines = Lines::new();
    lines.add(format_args!(
        "wrote {} ({}), {} entries",
        if path == "-" { "stdout" } else { &path },
        human_size(bytes.len() as u64),
        exported.package.len()
    ));
    lines.add(format_args!(
        "objects {total}: {in_prefab} in prefabs, {as_asset} as assets, {rejected} rejected"
    ));
    for (class, c) in &report.classes {
        lines.add(format_args!(
            "  {class:<22} total {:>5}  prefab {:>5}  asset {:>5}  rejected {:>5}",
            c.total, c.in_prefab, c.as_asset, c.rejected
        ));
    }
    lines.add(format_args!(
        "unresolved: {} missing shaders, {} unresolved scripts, {} dropped reference kinds",
        report.missing_shaders.len(),
        report.unresolved_scripts.len(),
        report.dropped_refs.len()
    ));
    // The names, so a Unity project's "missing" list can be traced without the JSON.
    for m in &report.missing_shaders {
        lines.add(format_args!(
            "  shader {} (path id {}, {} users)",
            printable(&m.shader),
            m.path_id,
            m.count
        ));
    }
    for s in &report.unresolved_scripts {
        let name = if s.namespace.is_empty() {
            format!("{}:{}", printable(&s.assembly), printable(&s.class))
        } else {
            format!(
                "{}:{}.{}",
                printable(&s.assembly),
                printable(&s.namespace),
                printable(&s.class)
            )
        };
        lines.add(format_args!("  script {name} ({} users)", s.count));
    }
    // Everything printed here describes what was written: that is a report, not a result.
    Ok(match a.out {
        Out::File(_) => Payload::with_report(doc, Lines::new(), lines),
        Out::Stdout => Payload::binary(doc, bytes, lines),
    })
}

/// Write the project tree (`<dir>/Assets/...` with `.meta` files) of a package.
async fn write_assets_dir(pkg: &Package, dir: &Path) -> Result<ProjectStats> {
    let mut stats = ProjectStats { files: 0, bytes: 0 };
    for (_, e) in pkg.entries() {
        let target = dir.join(&e.pathname);
        let meta = dir.join(format!("{}.meta", e.pathname));
        match &e.asset_bytes {
            Some(b) => {
                if let Some(parent) = target.parent() {
                    tokio::fs::create_dir_all(parent).await.write()?;
                }
                tokio::fs::write(&target, b)
                    .await
                    .with_context(|| format!("writing {}", target.display()))
                    .write()?;
                stats.files += 1;
                stats.bytes += b.len() as u64;
            }
            None => tokio::fs::create_dir_all(&target).await.write()?,
        }
        let text = e.meta.text();
        tokio::fs::write(&meta, text)
            .await
            .with_context(|| format!("writing {}", meta.display()))
            .write()?;
        stats.files += 1;
        stats.bytes += text.len() as u64;
    }
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::printable;

    #[test]
    fn control_characters_in_bundle_names_are_escaped() {
        assert_eq!(
            printable("VRChat/Mobile/Toon Standard"),
            "VRChat/Mobile/Toon Standard"
        );
        assert_eq!(printable("a\nb"), "a\\nb");
        let escaped = printable("x\u{1b}[2Jy\rz");
        assert!(
            !escaped.chars().any(char::is_control),
            "a control character survived: {escaped:?}"
        );
        assert!(escaped.starts_with("x"), "{escaped:?}");
    }
}
