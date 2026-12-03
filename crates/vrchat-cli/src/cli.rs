//! The clap command surface of `vrchat`.

use crate::input::Format;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
#[cfg(feature = "extract")]
use std::str::FromStr;

/// `vrchat`: VRChat avatar rig inspection and `.unitypackage` export.
///
/// `--json` is global: `vrchat --json avatar B` and `vrchat avatar B --json` are the same
/// command. Without it the human-readable form goes to stderr, and stdout stays empty unless
/// the command produces a file that goes there (`--out -`).
#[derive(Debug, Parser)]
#[command(name = "vrchat", version, about, long_about = None)]
pub struct Cli {
    /// Print exactly one JSON document on stdout instead of the human text on stderr.
    #[arg(long, global = true)]
    pub json: bool,
    /// The format of a `-` input when stdin cannot be sniffed.
    #[arg(long = "as", global = true, value_name = "bundle|package|json")]
    pub as_format: Option<Format>,
    /// The subcommand to run.
    #[command(subcommand)]
    pub cmd: Cmd,
}

/// Where a produced file goes: a path exactly as given, or stdout for `-`.
#[cfg(feature = "extract")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// The produced file is the payload of stdout (refused together with `--json`).
    Stdout,
    /// The produced file is written here.
    File(PathBuf),
}

#[cfg(feature = "extract")]
impl FromStr for Out {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> std::result::Result<Out, Self::Err> {
        Ok(if s == "-" {
            Out::Stdout
        } else {
            Out::File(PathBuf::from(s))
        })
    }
}

/// One `vrchat` subcommand.
#[derive(Debug, Subcommand)]
pub enum Cmd {
    /// Avatars: humanoid bones resolved to rig nodes by bone name.
    Avatar {
        /// The bundle (`-` = stdin).
        bundle: PathBuf,
    },
    /// Export the bundle as a `.unitypackage` (prefab, materials, textures, animations, assets).
    #[cfg(feature = "extract")]
    Package {
        /// The bundle (`-` = stdin).
        bundle: PathBuf,
        /// The `.unitypackage` to write; `-` or absent writes it to stdout.
        #[arg(long)]
        out: Option<Out>,
        /// Also write the project tree (`Assets/...` plus `.meta` files) here.
        #[arg(long)]
        assets_dir: Option<PathBuf>,
        /// JSON map: compiled shader name -> shader asset guid (`-` = stdin).
        #[arg(long)]
        shader_map: Option<PathBuf>,
        /// JSON map: `Assembly:Namespace.Class` -> script asset guid (`-` = stdin).
        #[arg(long)]
        script_map: Option<PathBuf>,
    },
    /// Recover the avatar in one step: write `<name>.unitypackage` and `<name>/` beside the
    /// working directory, using the shipped shader and script tables, and list the names
    /// a Unity project will still show as missing.
    #[cfg(feature = "extract")]
    Recover {
        /// The bundle (`-` = stdin).
        bundle: PathBuf,
        /// The `.unitypackage` to write (default: `<bundle name>.unitypackage`).
        #[arg(long)]
        out: Option<Out>,
        /// The project tree (default: `<bundle name>/`).
        #[arg(long)]
        assets_dir: Option<PathBuf>,
        /// JSON map layered over the shipped table (`-` = stdin).
        #[arg(long)]
        shader_map: Option<PathBuf>,
        /// JSON map layered over the shipped table (`-` = stdin).
        #[arg(long)]
        script_map: Option<PathBuf>,
    },
    /// List the entries of a `.unitypackage` and check its structure.
    PackageRead {
        /// The package (`-` = stdin).
        file: PathBuf,
    },
    /// Extract a `.unitypackage` to `<out>/<guid>/{asset,asset.meta,pathname,preview.png}`.
    PackageUnpack {
        /// The package (`-` = stdin).
        file: PathBuf,
        /// Output directory.
        #[arg(long)]
        out: PathBuf,
    },
}

impl Cmd {
    /// The subcommand name as typed on the command line.
    pub fn name(&self) -> &'static str {
        match self {
            Cmd::Avatar { .. } => "avatar",
            #[cfg(feature = "extract")]
            Cmd::Package { .. } => "package",
            #[cfg(feature = "extract")]
            Cmd::Recover { .. } => "recover",
            Cmd::PackageRead { .. } => "package-read",
            Cmd::PackageUnpack { .. } => "package-unpack",
        }
    }
}
