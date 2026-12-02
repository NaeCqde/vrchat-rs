# vrchat-rs

The VRChat side of the Rust Unity tooling: what an avatar bundle means beyond the Unity formats.

Depends on the core workspace `/Volumes/D/work/unity-rs` **by path** (`unity-io`, `unity-model`,
`unity-yaml`, `unity-yaml-bridge`, `unity-package`). Parsing, the typed model, Unity text assets
and version retargeting stay there; this repository only holds the avatar/rig and
`.unitypackage` assembly pipeline.

```
crates/unity-rig/       humanoid + skeleton binding (deps: unity-model, unity-io)
  src/lib.rs            `resolve_humanoid`, `resolve_skeleton`, `HumanoidBinding`, `SkeletonBinding`
  tests/humanoid.rs     every humanoid slot of the sample avatar maps to a rig node
crates/unity-export/    bundle -> `.unitypackage` (deps: unity-io, unity-model, unity-package, unity-yaml*)
  src/plan.rs           asset set, GUIDs, pathnames, owner table (bundle object -> asset + local file id)
  src/prefab.rs         prefab membership: root Transform -> GameObject, components, children
  src/link.rs           PPtr rewriting (`Linker`), shader/script resolution, reference statistics
  src/convert.rs        object -> YAML document; Texture2D -> PNG + `TextureImport` (texture.rs)
  src/names.rs, maps.rs deterministic GUIDs and pathnames; `--shader-map` / `--script-map` tables
  src/report.rs         the manifest (`Report::to_json`)
  src/shape/            the Unity-2022 asset layout the exporter targets (`specs`, `objects`, `pod`)
  tests/                determinism, structure, fidelity, texture output, shape diff
crates/vrchat-cli/      the `vrchat` binary
  src/cli.rs            `avatar`, `package`, `package-read`, `package-unpack`
  src/cmd/avatar.rs     humanoid bones and `m_TOS` paths resolved against the scene graph
  src/cmd/package.rs    `.unitypackage` write, list and unpack
```

## Commands

| command | what it does |
|---|---|
| `vrchat avatar <bundle> [--json]` | humanoid bones resolved to rig nodes by bone name, TOS paths resolved |
| `vrchat package <bundle> --out F.unitypackage [--assets-dir DIR] [--shader-map JSON] [--script-map JSON] [--json]` | export the bundle as a `.unitypackage`; `--assets-dir` also writes the project tree (`Assets/...` + `.meta`) |
| `vrchat package-read <file> [--json]` | entries (guid, pathname, importer, size) and structural problems |
| `vrchat package-unpack <file> --out DIR` | writes `DIR/<guid>/{asset,asset.meta,pathname,preview.png}` |

Input is always a UnityFS bundle (`.vrca .unity3d .bundle .bytes .ab`). Unity project text assets
are the core `unity` tool's business.

## Build and test

```
cargo build --offline --release      # needs ../unity-rs checked out next to this directory
cargo test  --offline --release      # bundle-dependent tests skip themselves when /tmp/sm4task is absent
cargo clippy --offline --all-targets -- -D warnings
cargo fmt --check
```

## Why the split

The core workspace stays a general Rust Unity library (bundle and text assets, typed model, scene
graph, format conversion). VRChat-specific knowledge — humanoid slots, avatar bundles, the
`.unitypackage` prefab/material/texture wiring this pipeline produces — lives here, so the core
does not grow VRChat assumptions and this side can change without touching the format layer.
