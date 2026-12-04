//! `vrchat-toolkit package-read` and `package-unpack`: `.unitypackage` I/O.

use crate::error::{Classify, Error, Kind, Result};
use crate::input::Source;
use crate::output::{Lines, Payload};
use anyhow::Context;
use serde_json::{json, Value};
use std::path::Path;
use unity_asset_io::sha256::sha256_hex;
use unity_asset_package::Package;
fn open(src: &Source) -> Result<Package> {
    Package::from_bytes(&src.bytes)
        .with_context(|| format!("reading {}", src.label()))
        .input()
}

/// Describe the entries of a `.unitypackage`.
pub fn read(src: &Source) -> Result<Payload> {
    let pkg = open(src)?;
    let problems = pkg.problems();
    let entries: Vec<Value> = pkg
        .entries()
        .map(|(g, e)| {
            json!({"guid": g.as_str(), "pathname": e.pathname,
                   "importer": e.meta.importer().map(|i| format!("{i:?}")),
                   "bytes": e.asset_bytes.as_ref().map(Vec::len),
                   "preview": e.preview.as_ref().map(Vec::len)})
        })
        .collect();

    // The listing is the result; the tally and the problems are its report.
    let mut lines = Lines::new();
    for e in &entries {
        lines.add(format_args!(
            "{} {:>10}  {}",
            e["guid"].as_str().unwrap_or(""),
            e["bytes"]
                .as_u64()
                .map_or("folder".to_owned(), |b| b.to_string()),
            e["pathname"].as_str().unwrap_or("")
        ));
    }
    let mut report = Lines::new();
    report.add(format_args!(
        "{} entries, {} problems",
        entries.len(),
        problems.len()
    ));
    for p in &problems {
        report.add(format_args!("  problem: {p}"));
    }

    let doc = json!({
        "package": src.label(),
        "entries": entries,
        "problems": problems,
        "skipped": pkg.skipped(),
    });
    Ok(Payload::with_report(doc, lines, report))
}

/// Extract a `.unitypackage` to `<out>/<guid>/...`.
pub async fn unpack(src: &Source, out: &Path) -> Result<Payload> {
    let pkg = open(src)?;
    let count = pkg.len();
    let entries: Vec<Value> = pkg
        .entries()
        .map(|(g, e)| {
            json!({
                "guid": g.as_str(),
                "pathname": e.pathname,
                "dir": out.join(g.as_str()).display().to_string(),
                "bytes": e.asset_bytes.as_ref().map(Vec::len),
                "sha256": e.asset_bytes.as_deref().map(sha256_hex),
            })
        })
        .collect();
    // `Package::unpack` writes the tree itself with `std::fs`, so it runs off the reactor.
    let dir = out.to_path_buf();
    tokio::task::spawn_blocking(move || pkg.unpack(&dir).write())
        .await
        .map_err(|e| {
            Error::new(
                Kind::Internal,
                anyhow::anyhow!("the unpack task failed: {e}"),
            )
        })??;
    let doc = json!({
        "package": src.label(),
        "out": out.display().to_string(),
        "entryCount": count,
        "entries": entries,
    });
    // The unpacked tree is the result; the tally of what was written is its report.
    let mut lines = Lines::new();
    lines.add(format_args!(
        "unpacked {count} entries to {}",
        out.display()
    ));
    Ok(Payload::with_report(doc, Lines::new(), lines))
}
