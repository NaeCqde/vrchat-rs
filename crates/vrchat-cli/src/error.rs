//! The failure kinds of the output contract: an [`Error`] pairs an `anyhow` error with the
//! [`Kind`] it belongs to.
//!
//! Every fallible step names its kind as it fails ([`Classify::input`], [`Classify::write`],
//! [`Classify::io`]); `main` reads it back for the exit code and the `--json` envelope. An
//! untagged failure comes from `?` alone and is a bug in the tool, [`Kind::Internal`].

use anyhow::Error as AnyError;
use serde_json::{json, Value};
use std::fmt;
use std::io::ErrorKind;

/// What kind of failure stopped the command; `--json` reports it as `error.kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A bad command line: unknown flag, missing argument (reported by clap).
    Usage,
    /// The input could not be read, parsed or understood.
    Input,
    /// An output file, directory or entry could not be written.
    Write,
    /// Reading or writing a stream (stdout) failed.
    Io,
    /// None of the above: a bug in the tool.
    Internal,
}

impl Kind {
    /// The name used in `error.kind`.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Usage => "usage",
            Kind::Input => "input",
            Kind::Write => "write",
            Kind::Io => "io",
            Kind::Internal => "internal",
        }
    }

    /// The process exit code of a failure of this kind: 2 usage, 3 input, 4 io (writing
    /// included), 5 internal. 0 is success and 1 is reserved for "nothing to report".
    pub fn exit_code(self) -> i32 {
        match self {
            Kind::Usage => 2,
            Kind::Input => 3,
            Kind::Write | Kind::Io => 4,
            Kind::Internal => 5,
        }
    }
}

/// A failure together with its [`Kind`]: what a subcommand returns when it fails.
#[derive(Debug)]
pub struct Error {
    kind: Kind,
    hint: Option<String>,
    inner: AnyError,
}

/// The result of a subcommand, `main`, or an output helper.
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// A failure of the given kind.
    pub fn new(kind: Kind, inner: AnyError) -> Error {
        Error {
            kind,
            hint: None,
            inner,
        }
    }

    /// A usage failure with an explicit suggestion.
    pub fn usage(message: impl std::fmt::Display, hint: &str) -> Error {
        Error::new(Kind::Usage, anyhow::anyhow!("{message}")).with_hint(hint)
    }

    /// This failure with a suggestion for the caller.
    pub fn with_hint(mut self, hint: &str) -> Error {
        self.hint = Some(hint.to_owned());
        self
    }

    /// The kind of this failure.
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The message: the same text the human form prints after `error: `.
    pub fn message(&self) -> String {
        format!("{:#}", self.inner)
    }

    /// A short suggestion: an explicit one, else one read off the cause.
    pub fn hint(&self) -> Option<String> {
        if self.hint.is_some() {
            return self.hint.clone();
        }
        let cause = self
            .inner
            .chain()
            .find_map(|c| c.downcast_ref::<std::io::Error>())?;
        match (self.kind, cause.kind()) {
            (Kind::Input, ErrorKind::NotFound) => Some("check the input path".to_owned()),
            (Kind::Write, ErrorKind::NotFound) => Some("check the output path".to_owned()),
            (_, ErrorKind::PermissionDenied) => Some("check permissions".to_owned()),
            _ => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}

/// A failure that was not tagged with a kind is a bug in the tool.
impl From<AnyError> for Error {
    fn from(e: AnyError) -> Error {
        Error::new(Kind::Internal, e)
    }
}

/// Name the failure kind of the errors produced by a fallible step.
pub trait Classify<T> {
    /// The input could not be read, parsed or understood.
    fn input(self) -> Result<T>;
    /// An output file or directory could not be written.
    fn write(self) -> Result<T>;
    /// A stream could not be read or written.
    fn io(self) -> Result<T>;
}

impl<T, E: Into<AnyError>> Classify<T> for std::result::Result<T, E> {
    fn input(self) -> Result<T> {
        self.map_err(|e| Error::new(Kind::Input, e.into()))
    }

    fn write(self) -> Result<T> {
        self.map_err(|e| Error::new(Kind::Write, e.into()))
    }

    fn io(self) -> Result<T> {
        self.map_err(|e| Error::new(Kind::Io, e.into()))
    }
}

/// The suggestion clap attached to a usage error: the nearest valid name or flag, if any.
pub fn usage_hint(e: &clap::Error) -> Option<String> {
    use clap::error::ContextKind;
    [
        ContextKind::SuggestedSubcommand,
        ContextKind::SuggestedArg,
        ContextKind::SuggestedValue,
    ]
    .into_iter()
    .find_map(|k| e.get(k))
    .map(|v| format!("did you mean '{v}'?"))
}

/// The `--json` error document:
/// `{"error":{"message":"...","kind":"...","command":"...","hint":"..."}}`.
///
/// `hint` is left out when there is no suggestion.
pub fn envelope(message: &str, kind: Kind, command: &str, hint: Option<&str>) -> Value {
    let mut error = json!({
        "message": message,
        "kind": kind.as_str(),
        "command": command,
    });
    if let Some(h) = hint {
        error["hint"] = json!(h);
    }
    json!({ "error": error })
}
