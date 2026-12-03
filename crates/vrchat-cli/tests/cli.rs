//! End-to-end checks of the `vrchat` binary against the sample bundle in `/tmp/sm4task`.
//!
//! stdout/stderr discipline itself is checked in `output_contract.rs`.

use std::path::PathBuf;
use std::process::Command;

const SAMPLE_B: &str = "/tmp/sm4task/sample_b.bundle";

/// Path of the `vrchat` binary cargo built for this test.
fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_vrchat"))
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
#[cfg(feature = "extract")]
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

/// `recover` writes `<name>.unitypackage` and `<name>/` beside the working directory, and the
/// shipped tables resolve most shader and script names on their own.
#[test]
#[cfg(feature = "extract")]
fn recover_writes_the_package_and_the_project_tree() {
    if !sample() {
        return;
    }
    let dir = temp_dir("recover");
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let out = Command::new(bin())
        .args(["--json", "recover", SAMPLE_B])
        .current_dir(&dir)
        .output()
        .expect("run vrchat");
    assert!(
        out.status.success(),
        "vrchat recover failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).expect("one JSON document");
    let package = dir.join("sample_b.unitypackage");
    assert!(package.is_file(), "{} was not written", package.display());
    assert!(dir.join("sample_b/Assets/sample_b").is_dir());
    assert_eq!(doc["recover"]["projectDir"], "sample_b");
    assert!(doc["totals"]["assets"].as_u64().unwrap_or(0) > 0);
    assert!(doc["recover"]["unresolvedShaders"].is_number());
}

/// `recover` refuses `--out -`: the project tree is the point, and the package never goes to
/// stdout here.
#[test]
#[cfg(feature = "extract")]
fn recover_refuses_a_package_on_stdout() {
    let out = Command::new(bin())
        .args(["recover", SAMPLE_B, "--out", "-"])
        .output()
        .expect("run vrchat");
    assert_eq!(out.status.code(), Some(2), "usage errors exit with 2");
    assert!(out.stdout.is_empty());
}
