# vrchat-rs

English | [日本語](README.md)

The VRChat side of the Rust Unity tooling. It reads an avatar bundle past the Unity formats and
works with the humanoid rig, then builds, inspects and unpacks `.unitypackage` files.

It depends on the core workspace `/Volumes/D/work/unity-rs` **by path** (`unity-io`, `unity-model`,
`unity-yaml`, `unity-yaml-bridge`, `unity-package`). Parsing, the typed model, Unity text assets
and version retargeting live there. This repository holds only the avatar and rig handling, plus
the pipeline that assembles a `.unitypackage`.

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
  src/output.rs         the output contract: `Payload`, `emit` (stdout data, stderr human text)
  src/diag.rs           `VRCHAT_LOG` diagnostics, on stderr
  src/error.rs          failure kinds, exit codes, the `--json` error envelope
  src/cmd/avatar.rs     humanoid bones and `m_TOS` paths resolved against the scene graph
  src/cmd/package.rs    `.unitypackage` write, list and unpack
```

## Commands

| command | what it does |
|---|---|
| `vrchat avatar <bundle> [--json]` | humanoid bones resolved to rig nodes by bone name, TOS paths resolved |
| `vrchat package <bundle> [--out F.unitypackage] [--assets-dir DIR] [--shader-map JSON] [--script-map JSON] [--json]` | export the bundle as a `.unitypackage`; `--assets-dir` also writes a project tree (`Assets/...` + `.meta`) |
| `vrchat package-read <file> [--json]` | entries (guid, pathname, importer, size) and structural problems |
| `vrchat package-unpack <file> --out DIR [--json]` | writes `DIR/<guid>/{asset,asset.meta,pathname,preview.png}` |

Input is always a UnityFS bundle (`.vrca .unity3d .bundle .bytes .ab`), or `-` for stdin. The
global `--as bundle|package|json` names the format when a `-` input cannot be sniffed. Unity
project text assets belong to the core `unity` tool.

## Output contract

**stdout is data only.** It carries either exactly one JSON document (`--json`) or the produced
file's bytes (`--out -` without `--json`), and nothing else — one trailing newline at most.
**Everything human-readable goes to stderr**, in both modes: the human result text, tables,
reports of what was written, progress, warnings, log lines, `--help`/`--version`, and the human
error. So without `--json` a command that only reports leaves stdout empty, and a command that
writes a file leaves stdout empty unless `--out -`.

For an AI caller, stdout is data only: JSON with `--json`, file bytes with `--out -`. Read stderr
for everything a human reads. On failure, stdout is `{"error":"please read stderr"}` and stderr
holds the error object.

`--json` is global: `vrchat --json <sub> …` and `vrchat <sub> … --json` are the same command.
The document is buffered and written once, after all fallible work, so a failure never leaves a
partial document behind. Keys are lowerCamelCase; a command that writes files names them, with
byte counts and sha256.

```sh
vrchat avatar  B.vrca --json            # {"avatarCount":1,"avatars":[{"name":…,"humanBones":[…],"skeleton":[…]}]}
vrchat package B.vrca --out F.unitypackage --json
                                        # {"bundleName":…,"totals":{…},"classes":[…],"assets":[…],"archive":{…},"references":{…}}
vrchat package-read F.unitypackage --json
                                        # {"package":…,"entries":[{"guid":…,"pathname":…,"bytes":…}],"problems":[],"skipped":…}
vrchat package-unpack F.unitypackage --out DIR --json
                                        # {"package":…,"out":…,"entryCount":2440,"entries":[{"guid":…,"pathname":…,"bytes":…,"sha256":…}]}
```

`--out -` and `--json` cannot both own stdout: that combination is a usage error.

### Diagnostics

`VRCHAT_LOG` sets the stderr log level: `off`, `error`, `warn` (the default), `info`, `debug`
(`trace` counts as `debug`). Log lines are `[level] …` on stderr and never on stdout.

### Exit codes

| code | meaning |
|---|---|
| 0 | success |
| 1 | nothing to report (reserved; no command means this today) |
| 2 | usage: bad command line (`kind: "usage"`) |
| 3 | input: an input could not be read, parsed or understood (`kind: "input"`) |
| 4 | io: a file or stream could not be written, or a stream read failed (`kind: "write"`, `"io"`) |
| 5 | internal: a bug in the tool (`kind: "internal"`) |

### Failures

With `--json` a failure prints exactly one line on stdout, `{"error":"please read stderr"}`,
and one JSON object on stderr:

```json
{"error":{"message":"reading /nope/b.vrca: No such file or directory","kind":"input","command":"avatar","hint":"check the input path"}}
```

`message` is the same text the human form prints after `error: `; `hint` appears only when there
is a suggestion. Without `--json` the failure is `error: <message>` on stderr and stdout stays
empty.

## Build and test

```
cargo build --offline --release      # needs ../unity-rs checked out next to this directory
cargo test  --offline --release      # bundle-dependent tests skip themselves when /tmp/sm4task is absent
cargo clippy --offline --all-targets -- -D warnings
cargo fmt --check
```

## Why the split

The core workspace stays a general Rust Unity library (bundle and text assets, typed model, scene
graph, format conversion). VRChat-specific knowledge lives here: humanoid slots, avatar bundles,
and the `.unitypackage` prefab/material/texture wiring this pipeline produces. That keeps VRChat
assumptions out of the core, and lets this side change without touching the format layer.
