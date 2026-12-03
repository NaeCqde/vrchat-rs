//! The clap command surface of `vrchat-toolkit`.

use crate::input::Format;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::str::FromStr;

/// `vrchat-toolkit`: VRChat avatar rig inspection and `.unitypackage` export.
///
/// `--json` is global: `vrchat-toolkit --json avatar B` and `vrchat-toolkit avatar B --json` are the same
/// command. Without it the human-readable form goes to stderr, and stdout stays empty unless
/// the command produces a file that goes there (`--out -`).
#[derive(Debug, Parser)]
#[command(name = "vrchat-toolkit", version, about, long_about = None)]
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// The produced file is the payload of stdout (refused together with `--json`).
    Stdout,
    /// The produced file is written here.
    File(PathBuf),
}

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

/// One `vrchat-toolkit` subcommand.
#[derive(Debug, Subcommand)]
pub enum Cmd {
    /// Avatars: humanoid bones resolved to rig nodes by bone name.
    Avatar {
        /// The bundle (`-` = stdin).
        bundle: PathBuf,
    },
    /// Export the bundle as a `.unitypackage` (prefab, materials, textures, animations, assets).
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
    /// Collect the shader and script tables from a project folder (`Assets` or above), a
    /// `.unitypackage` or a `.zip`, and write `shader-map.json` and `script-map.json`.
    Map {
        /// A project folder, a `.unitypackage` or a `.zip` (`-` = a package on stdin).
        #[arg(required = true, num_args = 1..)]
        inputs: Vec<PathBuf>,
        /// Where to write the tables (default: the working directory).
        #[arg(long)]
        out: Option<PathBuf>,
        /// Start from this shader map instead of the shipped table.
        #[arg(long)]
        shader_map: Option<PathBuf>,
        /// Start from this script map instead of the shipped table.
        #[arg(long)]
        script_map: Option<PathBuf>,
    },
    /// Restore the avatar in one step: write `<name>.unitypackage` and `<name>/` beside the
    /// working directory, using the shipped shader and script tables, and list the names
    /// a Unity project will still show as missing.
    Restore {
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
            Cmd::Package { .. } => "package",
            Cmd::Restore { .. } => "restore",
            Cmd::PackageRead { .. } => "package-read",
            Cmd::PackageUnpack { .. } => "package-unpack",
            Cmd::Map { .. } => "map",
        }
    }
}
