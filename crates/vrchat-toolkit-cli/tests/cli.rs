//! End-to-end checks of the `vrchat-toolkit` binary against the sample bundle in `/tmp/sm4task`.
//!
//! stdout/stderr discipline itself is checked in `output_contract.rs`.

use std::path::PathBuf;
use std::process::Command;

const SAMPLE_B: &str = "/tmp/sm4task/sample_b.bundle";

/// Path of the `vrchat-toolkit` binary cargo built for this test.
fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_vrchat-toolkit"))
}

/// Run the binary and parse its single JSON line.
fn json_of(args: &[&str]) -> serde_json::Value {
    let out = Command::new(bin()).args(args).output().expect("run vrchat");
    assert!(
        out.status.success(),
        "vrchat {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).expect("one JSON document")
}

/// Whether the sample bundle is there; a test that needs it returns early (with a note) when not.
fn sample() -> bool {
    let present = std::path::Path::new(SAMPLE_B).is_file();
    if !present {
        eprintln!("skipping: {SAMPLE_B} is missing");
    }
    present
}

/// A fresh scratch directory under the system temp dir.
fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vrchat-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn avatar_resolves_every_humanoid_bone() {
    if !sample() {
        return;
    }
    let a = json_of(&["avatar", SAMPLE_B, "--json"]);
    assert_eq!(a["avatarCount"], 1);
    assert_eq!(a["avatars"][0]["humanBoneCount"], 53);
    assert_eq!(a["avatars"][0]["resolvedHumanBones"], 53);
    assert!(a["avatars"][0]["tosResolved"].as_u64().expect("tos") > 0);
}

#[test]
fn package_read_and_unpack_agree_with_package() {
    if !sample() {
        return;
    }
    let dir = temp_dir("package");
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let file = dir.join("b.unitypackage");
    let file_s = file.to_str().expect("utf-8 path");
    let assets = dir.join("project");
    let manifest = json_of(&[
        "package",
        SAMPLE_B,
        "--out",
        file_s,
        "--assets-dir",
        assets.to_str().expect("utf-8 path"),
        "--json",
    ]);
    let entries = manifest["archive"]["entries"].as_u64().expect("entries");
    assert_eq!(manifest["totals"]["assets"].as_u64(), Some(entries));
    assert!(assets.join("Assets/sample_b").is_dir());
    let read = json_of(&["package-read", file_s, "--json"]);
    assert_eq!(
        read["entries"].as_array().expect("entries").len() as u64,
        entries
    );
    assert!(read["problems"].as_array().expect("problems").is_empty());
    let out = dir.join("unpacked");
    let r = Command::new(bin())
        .args([
            "package-unpack",
            file_s,
            "--out",
            out.to_str().expect("utf-8"),
        ])
        .output()
        .expect("run vrchat");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        std::fs::read_dir(&out).expect("out dir").count() as u64,
        entries
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_missing_input_exits_non_zero() {
    let out = Command::new(bin())
        .args(["avatar", "/nonexistent/bundle.vrca", "--json"])
        .output()
        .expect("run vrchat");
    assert!(!out.status.success());
    let doc: serde_json::Value =
        serde_json::from_slice(&out.stderr).expect("the failure envelope is one document");
    assert_eq!(doc["error"]["kind"], "input");
}

/// `package` writes `output.unitypackage` when `--out` is absent, and the shipped tables
/// resolve most shader and script names on their own.
#[test]
fn package_writes_output_unitypackage_by_default() {
    if !sample() {
        return;
    }
    let dir = temp_dir("package-default");
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let out = Command::new(bin())
        .args(["--json", "package", SAMPLE_B])
        .current_dir(&dir)
        .output()
        .expect("run vrchat");
    assert!(
        out.status.success(),
        "vrchat-toolkit package failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).expect("one JSON document");
    let package = dir.join("output.unitypackage");
    assert!(package.is_file(), "{} was not written", package.display());
    assert_eq!(doc["archive"]["path"], "output.unitypackage");
    assert!(doc["totals"]["assets"].as_u64().unwrap_or(0) > 0);
    assert!(doc["unresolved"]["missingShader"].is_array());
}

/// `--assets-dir` also writes the project tree, and bare `--assets-dir` writes it to `output/`.
#[test]
fn package_writes_the_project_tree_only_with_assets_dir() {
    if !sample() {
        return;
    }
    let dir = temp_dir("package-tree");
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let out = Command::new(bin())
        .args(["--json", "package", SAMPLE_B, "--assets-dir"])
        .current_dir(&dir)
        .output()
        .expect("run vrchat");
    assert!(
        out.status.success(),
        "vrchat-toolkit package failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).expect("one JSON document");
    assert!(dir.join("output.unitypackage").is_file());
    assert!(
        doc["projectDir"]["path"] == "output",
        "projectDir was {}",
        doc["projectDir"]
    );
    assert!(out.stderr.is_empty() || !String::from_utf8_lossy(&out.stderr).contains("panicked"));
}

/// `map` scans a project folder and writes the two tables, starting from the shipped rows.
#[test]
fn map_collects_a_shader_and_a_script_from_a_project_folder() {
    let dir = temp_dir("map-project");
    let assets = dir.join("Assets");
    std::fs::create_dir_all(&assets).expect("create Assets");
    std::fs::write(assets.join("Toon.shader"), "Shader \"Test/Toon\" {\n}\n").expect("shader");
    std::fs::write(
        assets.join("Toon.shader.meta"),
        "fileFormatVersion: 2\nguid: 0123456789abcdef0123456789abcdef\n",
    )
    .expect("shader meta");
    std::fs::write(
        assets.join("Extra.cs"),
        "namespace Test {\n  public class Extra {}\n}\n",
    )
    .expect("script");
    std::fs::write(
        assets.join("Extra.cs.meta"),
        "fileFormatVersion: 2\nguid: fedcba9876543210fedcba9876543210\n",
    )
    .expect("script meta");

    let out = dir.join("tables");
    let dir_text = dir.display().to_string();
    let out_text = out.display().to_string();
    let report = json_of(&["map", &dir_text, "--out", &out_text, "--json"]);
    assert_eq!(report["inputs"][0]["kind"], "folder");
    assert_eq!(report["inputs"][0]["shaders"], 1);
    assert_eq!(report["inputs"][0]["scripts"], 1);
    // The shipped rows stay, and the scanned ones come after them.
    assert!(report["shaderMap"]["count"].as_u64().unwrap() > 1);
    assert!(report["scriptMap"]["count"].as_u64().unwrap() > 1);

    let shaders = std::fs::read_to_string(out.join("shader-map.json")).expect("shader map");
    assert!(
        shaders.contains(
            "\"Test/Toon\": {\"guid\": \"0123456789abcdef0123456789abcdef\", \"fileID\": 4800000}"
        ),
        "the scanned shader names the project's guid: {shaders}"
    );
    let scripts = std::fs::read_to_string(out.join("script-map.json")).expect("script map");
    assert!(
        scripts.contains("\"Test.Extra\": {\"guid\": \"fedcba9876543210fedcba9876543210\", \"fileID\": 11500000}"),
        "the scanned script names the project's guid: {scripts}"
    );
}
