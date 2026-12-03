//! Input sources: a file, a named pipe, a character device, `/dev/fd/N`, `-` for stdin.
//!
//! Every input is read into memory by reading to EOF, so a path may be anything that opens
//! for reading: nothing stats for a size, seeks or maps the file.
//!
//! The format comes from `--as`, else from the extension, else from the content: `UnityFS\0`
//! is a bundle, `1f 8b` or a tar header a `.unitypackage`, `{` a JSON map. A `-` or
//! extensionless input (a FIFO, `/dev/fd/N`, `<(cmd)`) is always sniffed.

use crate::diag::debug;
use crate::error::{Classify, Error, Kind, Result};
use anyhow::Context;
use clap::ValueEnum;
use std::cell::Cell;
use std::path::Path;
use tokio::io::{AsyncRead, AsyncReadExt};

/// The path argument that means stdin.
const STDIN: &str = "-";

/// The format of an input, as `--as` names it.
///
/// The core `unity` tool has the text-asset formats; this binary reads bundles, packages and
/// ref maps only, and names the formats it does read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// A UnityFS bundle (`.vrca .unity3d .bundle .bytes .ab`).
    Bundle,
    /// A `.unitypackage` archive (gzipped or plain tar).
    Package,
    /// A JSON reference map (`--shader-map`, `--script-map`).
    Json,
}

impl Format {
    /// The name used in messages.
    pub fn as_str(self) -> &'static str {
        match self {
            Format::Bundle => "bundle",
            Format::Package => "package",
            Format::Json => "json",
        }
    }
}

/// The formats `--as` accepts, as an error hint lists them.
const AS_HINT: &str = "pass --as bundle, --as package or --as json";

/// The stdin budget of one command: stdin can be read once.
#[derive(Default)]
pub struct Stdin {
    claimed_by: Cell<Option<&'static str>>,
}

impl Stdin {
    /// Nothing read from stdin yet.
    pub fn new() -> Stdin {
        Stdin::default()
    }
}

/// One input, read into memory.
pub struct Source {
    /// The bytes of the input.
    pub bytes: Vec<u8>,
    /// The path exactly as given, or `-` for stdin: what messages and documents show, never
    /// canonicalised.
    pub label: String,
}

impl Source {
    /// How the input is named in messages and documents.
    pub fn label(&self) -> &str {
        &self.label
    }
}

/// The format a file name announces, if any.
fn from_extension(path: &Path) -> Option<Format> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "vrca" | "unity3d" | "bundle" | "bytes" | "ab" => Some(Format::Bundle),
        "unitypackage" => Some(Format::Package),
        "json" => Some(Format::Json),
        _ => None,
    }
}

/// The format the content announces, if it announces one this binary reads.
fn sniff(bytes: &[u8]) -> Option<Format> {
    if bytes.starts_with(b"UnityFS\0") {
        return Some(Format::Bundle);
    }
    if bytes.starts_with(&[0x1f, 0x8b]) || bytes.get(257..262) == Some(b"ustar") {
        return Some(Format::Package);
    }
    let first = bytes.iter().find(|b| !b.is_ascii_whitespace())?;
    (*first == b'{').then_some(Format::Json)
}

/// Whether the content announces a Unity text asset (`%YAML` or `--- !u!`), which the core
/// `unity` tool reads and this one does not.
fn looks_like_text(bytes: &[u8]) -> bool {
    bytes.starts_with(b"%YAML") || bytes.starts_with(b"--- !u!")
}

/// The failure of an input whose bytes announce no format at all.
fn unknown(bytes: &[u8], label: &str) -> Error {
    if looks_like_text(bytes) {
        return Error::new(
            Kind::Input,
            anyhow::anyhow!("{label} holds a Unity text asset, which this tool does not read"),
        )
        .with_hint("the core `unity` tool reads text assets; pass --as bundle for a bundle");
    }
    Error::new(
        Kind::Input,
        anyhow::anyhow!("{label}: cannot tell which format this input is"),
    )
    .with_hint(AS_HINT)
}

/// Read a stream to EOF. The path may be a FIFO or a device, so the length is not known.
async fn read_stream(reader: &mut (impl AsyncRead + Unpin), label: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .await
        .with_context(|| format!("reading {label}"))
        .io()?;
    Ok(bytes)
}

/// Read `arg` as `format`; `--as` (`forced`) overrides the extension and the sniffing.
///
/// `what` names the input in messages ("the bundle") and lets a second stdin read say which
/// input already holds it.
pub async fn read(
    arg: &Path,
    format: Format,
    forced: Option<Format>,
    what: &'static str,
    stdin: &Stdin,
) -> Result<Source> {
    if let Some(f) = forced {
        if f != format {
            return Err(Error::usage(
                format!(
                    "{what} is read as a {}, not as a {}",
                    format.as_str(),
                    f.as_str()
                ),
                "drop --as",
            ));
        }
    }
    let label = arg.display().to_string();
    let bytes = if arg == Path::new(STDIN) {
        if let Some(other) = stdin.claimed_by.get() {
            return Err(Error::usage(
                format!("stdin already holds {other}: a command reads stdin at most once"),
                "pass one of the two inputs as a file",
            ));
        }
        stdin.claimed_by.set(Some(what));
        let mut input = tokio::io::stdin();
        read_stream(&mut input, &label).await?
    } else {
        let mut file = tokio::fs::File::open(arg)
            .await
            .with_context(|| format!("reading {label}"))
            .input()?;
        read_stream(&mut file, &label).await?
    };
    debug!("read {label}: {} bytes", bytes.len());
    let declared = forced.or_else(|| from_extension(arg));
    let found = match declared {
        Some(f) => f,
        None => sniff(&bytes).ok_or_else(|| unknown(&bytes, &label))?,
    };
    if found != format {
        let hint = format!(
            "pass a {} input, or --as {} if the content really is one",
            format.as_str(),
            format.as_str()
        );
        return Err(Error::new(
            Kind::Input,
            anyhow::anyhow!(
                "{label} is a {}, but {what} is read as a {}",
                found.as_str(),
                format.as_str()
            ),
        )
        .with_hint(&hint));
    }
    debug!("{label} is a {}", format.as_str());
    Ok(Source { bytes, label })
}
