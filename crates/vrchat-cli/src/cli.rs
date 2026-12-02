//! The clap command surface of `vrchat`.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// `vrchat`: VRChat avatar rig inspection and `.unitypackage` export.
#[derive(Debug, Parser)]
#[command(name = "vrchat", version, about, long_about = None)]
pub struct Cli {
    /// The subcommand to run.
    #[command(subcommand)]
    pub cmd: Cmd,
}

/// One `vrchat` subcommand.
#[derive(Debug, Subcommand)]
pub enum Cmd {
    /// Avatars: humanoid bones resolved to rig nodes by bone name.
    Avatar {
        /// The bundle.
        bundle: PathBuf,
        /// Print one JSON document.
        #[arg(long)]
        json: bool,
    },
    /// Export the bundle as a `.unitypackage` (prefab, materials, textures, animations, assets).
    Package {
        /// The bundle.
        bundle: PathBuf,
        /// The `.unitypackage` to write.
        #[arg(long)]
        out: PathBuf,
        /// Also write the project tree (`Assets/...` plus `.meta` files) here.
        #[arg(long)]
        assets_dir: Option<PathBuf>,
        /// JSON map: compiled shader name -> shader asset guid.
        #[arg(long)]
        shader_map: Option<PathBuf>,
        /// JSON map: `Assembly:Namespace.Class` -> script asset guid.
        #[arg(long)]
        script_map: Option<PathBuf>,
        /// Print the manifest as one JSON document.
        #[arg(long)]
        json: bool,
    },
    /// List the entries of a `.unitypackage` and check its structure.
    PackageRead {
        /// The package.
        file: PathBuf,
        /// Print one JSON document.
        #[arg(long)]
        json: bool,
    },
    /// Extract a `.unitypackage` to `<out>/<guid>/{asset,asset.meta,pathname,preview.png}`.
    PackageUnpack {
        /// The package.
        file: PathBuf,
        /// Output directory.
        #[arg(long)]
        out: PathBuf,
    },
}
