//! The output contract: stdout is data only, everything human-readable is on stderr.
//!
//! A subcommand returns a [`Payload`] holding the result in both of its forms. [`emit`] writes
//! stdout once, after all fallible work, so a failure can never leave half a document behind.
//!
//! * stdout: exactly one JSON document with `--json`, or the produced file's bytes when the
//!   produced file is the payload (`--out -`); nothing else, ever.
//! * stderr: the human-readable result, the report of what was done, progress, warnings.
//!
//! With `--json` the human text is not printed at all: the document holds those facts already.

use crate::diag::debug;
use crate::error::{Classify, Result};
use serde_json::Value;
use std::fmt::Arguments;
use tokio::io::AsyncWriteExt;

/// The result of one subcommand: its structured form, its human-readable form, its report.
pub struct Payload {
    /// The single document printed with `--json`.
    pub json: Value,
    /// The result in human-readable form, printed on stderr without `--json`.
    pub text: String,
    /// What was done to produce the result: a diagnostic on stderr, in both modes.
    pub report: String,
    /// A produced file whose bytes are the payload of stdout (a binary payload command).
    pub payload: Option<Vec<u8>>,
}

impl Payload {
    /// A result that is the same thing in both forms and needs no report.
    pub fn new(json: Value, lines: Lines) -> Payload {
        Payload {
            json,
            text: lines.into_string(),
            report: String::new(),
            payload: None,
        }
    }

    /// A result plus a report of what was done to produce it.
    pub fn with_report(json: Value, result: Lines, report: Lines) -> Payload {
        Payload {
            json,
            text: result.into_string(),
            report: report.into_string(),
            payload: None,
        }
    }

    /// A command whose payload is the produced file: the bytes are stdout's result, and the
    /// report goes to stderr.
    #[cfg(feature = "extract")]
    pub fn binary(json: Value, bytes: Vec<u8>, report: Lines) -> Payload {
        Payload {
            json,
            text: String::new(),
            report: report.into_string(),
            payload: Some(bytes),
        }
    }
}

/// Human-readable output under construction: one string per line.
#[derive(Default)]
pub struct Lines {
    lines: Vec<String>,
}

impl Lines {
    /// An empty text.
    pub fn new() -> Lines {
        Lines::default()
    }

    /// Add one line, formatted like `format!`.
    pub fn add(&mut self, args: Arguments<'_>) {
        self.lines.push(args.to_string());
    }

    /// The finished text: lines joined by newlines, with a trailing newline when non-empty.
    pub fn into_string(self) -> String {
        let mut s = self.lines.join("\n");
        if !s.is_empty() {
            s.push('\n');
        }
        s
    }
}

/// Write the finished payload.
///
/// With `--json` the document is the only thing written (stdout); otherwise the human text and
/// the report go to stderr and stdout gets the produced file's bytes, if the payload is a file.
pub async fn emit(payload: Payload, json: bool) -> Result<()> {
    let Payload {
        json: doc,
        text,
        report,
        payload,
    } = payload;
    if json {
        let mut s = doc.to_string();
        s.push('\n');
        debug!("document: {} bytes on stdout", s.len());
        return write_stdout(s.as_bytes()).await;
    }
    write_stderr(&text).await?;
    write_stderr(&report).await?;
    match payload {
        Some(bytes) => {
            debug!("payload: {} bytes on stdout", bytes.len());
            write_stdout(&bytes).await
        }
        None => Ok(()),
    }
}

/// Write human-readable text on stderr.
async fn write_stderr(report: &str) -> Result<()> {
    if report.is_empty() {
        return Ok(());
    }
    let mut err = tokio::io::stderr();
    err.write_all(report.as_bytes()).await.io()?;
    err.flush().await.io()
}

/// Write bytes to stdout and flush them.
async fn write_stdout(bytes: &[u8]) -> Result<()> {
    let mut out = tokio::io::stdout();
    out.write_all(bytes).await.io()?;
    out.flush().await.io()
}

/// Format a byte count compactly (`1.5 MiB`).
#[cfg(feature = "extract")]
pub fn human_size(n: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let mut v = n as f64;
    let mut u = 0;
    while v >= 1024.0 && u + 1 < UNITS.len() {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{n} B")
    } else {
        format!("{v:.1} {}", UNITS[u])
    }
}
