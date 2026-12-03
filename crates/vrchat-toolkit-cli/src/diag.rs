//! Diagnostics: log and progress lines, on stderr only.
//!
//! `VRCHAT_LOG` selects the level: `off`, `error`, `warn` (the default), `info`, `debug`
//! (`trace` counts as `debug`). Nothing here writes to stdout — stdout carries the result and
//! nothing else, with or without `--json`.

use std::sync::OnceLock;

/// How much diagnostics to print.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Nothing at all.
    Off,
    /// Failures only.
    Error,
    /// Failures and warnings, the default.
    Warn,
    /// Also progress.
    Info,
    /// Also the details of what the tool is doing.
    Debug,
}

impl Level {
    /// The level named by `VRCHAT_LOG`, if it names one.
    fn parse(s: &str) -> Option<Level> {
        match s.trim().to_ascii_lowercase().as_str() {
            "off" => Some(Level::Off),
            "error" => Some(Level::Error),
            "warn" | "warning" => Some(Level::Warn),
            "info" => Some(Level::Info),
            "debug" | "trace" => Some(Level::Debug),
            _ => None,
        }
    }

    /// The name shown at the start of a diagnostic line.
    fn name(self) -> &'static str {
        match self {
            Level::Off => "off",
            Level::Error => "error",
            Level::Warn => "warn",
            Level::Info => "info",
            Level::Debug => "debug",
        }
    }
}

/// The level `VRCHAT_LOG` asks for, read once.
fn threshold() -> Level {
    static LEVEL: OnceLock<Level> = OnceLock::new();
    *LEVEL.get_or_init(|| {
        std::env::var("VRCHAT_LOG")
            .ok()
            .as_deref()
            .and_then(Level::parse)
            .unwrap_or(Level::Warn)
    })
}

/// Whether diagnostics at `level` are printed.
pub fn enabled(level: Level) -> bool {
    level != Level::Off && level <= threshold()
}

/// Print one diagnostic line on stderr.
pub fn log(level: Level, args: std::fmt::Arguments<'_>) {
    if enabled(level) {
        eprintln!("[{}] {args}", level.name());
    }
}

/// A debug diagnostic: details of what the tool is doing, on stderr.
macro_rules! debug {
    ($($arg:tt)*) => {
        crate::diag::log(crate::diag::Level::Debug, format_args!($($arg)*))
    };
}

pub(crate) use debug;
