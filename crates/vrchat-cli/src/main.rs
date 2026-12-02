//! `vrchat`: the VRChat side of the Unity tooling — humanoid rig inspection and
//! `.unitypackage` export from an avatar bundle.
//!
//! The input of every subcommand is a UnityFS bundle (`.vrca .unity3d .bundle .bytes .ab`);
//! Unity project text assets are the core `unity` tool's business.
//!
//! Every subcommand takes `--json` and then prints exactly one JSON document on stdout
//! (nothing else); without it a compact human-readable form is printed. Diagnostics go
//! to stderr and any failure exits non-zero.

mod cli;
mod cmd;
mod output;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Cmd};

fn run(cli: Cli) -> Result<()> {
    match cli.cmd {
        Cmd::Avatar { bundle, json } => cmd::avatar::run(&bundle, json),
        Cmd::Package {
            bundle,
            out,
            assets_dir,
            shader_map,
            script_map,
            json,
        } => cmd::package::run(&cmd::package::Args {
            bundle,
            out,
            assets_dir,
            shader_map,
            script_map,
            json,
        }),
        Cmd::PackageRead { file, json } => cmd::package::read(&file, json),
        Cmd::PackageUnpack { file, out } => cmd::package::unpack(&file, &out),
    }
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}
