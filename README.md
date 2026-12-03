# vrchat-rs

[English](README.en.md) | 日本語

VRChat のアバターと `.unitypackage` を扱う Rust 製 CLI です。bundle から humanoid と rig を解決し、`.unitypackage` を組み立て・読み取り・展開します。

コアのワークスペース `/Volumes/D/work/unity-rs` に**パス指定で**依存します（`unity-io`、`unity-model`、`unity-yaml`、`unity-yaml-bridge`、`unity-package`）。パース、型付きモデル、Unity のテキストアセット、バージョンの付け替えはコアにあります。このリポジトリが持つのは、アバターと rig の扱い、そして `.unitypackage` を組み立てる処理だけです。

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

## コマンド

| コマンド | 内容 |
|---|---|
| `vrchat avatar <bundle> [--json]` | humanoid のボーンをボーン名で rig のノードに解決し、TOS のパスも解決する |
| `vrchat package <bundle> [--out F.unitypackage] [--assets-dir DIR] [--shader-map JSON] [--script-map JSON] [--json]` | bundle を `.unitypackage` にエクスポートする。`--assets-dir` を付けるとプロジェクトツリー（`Assets/...` + `.meta`）も書き出す |
| `vrchat package-read <file> [--json]` | エントリ（guid、pathname、インポーター、サイズ）と構造上の問題 |
| `vrchat package-unpack <file> --out DIR [--json]` | `DIR/<guid>/{asset,asset.meta,pathname,preview.png}` を書き出す |

入力は常に UnityFS の bundle（`.vrca .unity3d .bundle .bytes .ab`）、または標準入力の `-` です。`-` の入力を判別できないときは、グローバルの `--as bundle|package|json` がその形式を指定します。Unity プロジェクトのテキストアセットは、コアの `unity` ツールの担当です。

## 出力契約

**標準出力に載せるのはデータだけです。** 載るのは、ちょうど 1 つの JSON ドキュメント（`--json`）か、生成したファイルのバイト列（`--json` なしの `--out -`）のどちらか一方だけです。それ以外は何も出しません（末尾の改行は最大 1 つ）。**人間が読むものはすべて標準エラー出力に出します。** これはどちらのモードでも同じです。対象は、人間向けの結果テキスト、表、何を書き出したかの報告、進捗、警告、ログ行、`--help`/`--version`、そして人間向けのエラーです。そのため `--json` なしでは、報告だけのコマンドは標準出力を空のままにします。ファイルを書き出すコマンドも、`--out -` でない限り標準出力は空です。

AI から呼ぶときは、標準出力がデータだけです（`--json` なら JSON、`--out -` ならファイルのバイト列）。人間が読むものは、標準エラー出力から読みます。失敗すると、標準出力は `{"error":"please read stderr"}` になり、標準エラー出力にエラーオブジェクトが入ります。

`--json` はグローバルです。`vrchat --json <sub> …` と `vrchat <sub> … --json` は同じコマンドになります。ドキュメントはバッファされ、失敗しうる処理をすべて終えた後に一度だけ書き出されます。そのため失敗しても、中途半端なドキュメントは残りません。キーは lowerCamelCase です。ファイルを書き出すコマンドは、そのファイル名をバイト数と sha256 とともに報告します。

```sh
vrchat avatar  B.vrca --json            # {"avatarCount":1,"avatars":[{"name":…,"humanBones":[…],"skeleton":[…]}]}
vrchat package B.vrca --out F.unitypackage --json
                                        # {"bundleName":…,"totals":{…},"classes":[…],"assets":[…],"archive":{…},"references":{…}}
vrchat package-read F.unitypackage --json
                                        # {"package":…,"entries":[{"guid":…,"pathname":…,"bytes":…}],"problems":[],"skipped":…}
vrchat package-unpack F.unitypackage --out DIR --json
                                        # {"package":…,"out":…,"entryCount":2440,"entries":[{"guid":…,"pathname":…,"bytes":…,"sha256":…}]}
```

`--out -` と `--json` は同時に標準出力を占有できません。この組み合わせは使用方法のエラーです。

### 診断

`VRCHAT_LOG` は標準エラー出力のログレベルを設定します: `off`、`error`、`warn`（既定）、`info`、`debug`（`trace` は `debug` として扱います）。ログ行は `[level] …` の形で標準エラー出力に出て、標準出力には決して出ません。

### 終了コード

| コード | 意味 |
|---|---|
| 0 | 成功 |
| 1 | 報告することがない（予約済み。現時点でこの値を返すコマンドはない） |
| 2 | 使用方法: コマンドラインが不正（`kind: "usage"`） |
| 3 | 入力: 入力を読めない、パースできない、理解できない（`kind: "input"`） |
| 4 | io: ファイルやストリームを書き出せない、またはストリームの読み取りに失敗した（`kind: "write"`、`"io"`） |
| 5 | 内部: ツール側のバグ（`kind: "internal"`） |

### 失敗

`--json` を付けた場合、失敗すると標準出力に 1 行だけ `{"error":"please read stderr"}` を出します。標準エラー出力には JSON オブジェクトを 1 つ出します:

```json
{"error":{"message":"reading /nope/b.vrca: No such file or directory","kind":"input","command":"avatar","hint":"check the input path"}}
```

`message` は、人間向けの形式が `error: ` の後に出すのと同じテキストです。`hint` は提案があるときだけ現れます。`--json` なしでは、失敗は標準エラー出力の `error: <message>` になり、標準出力は空のままです。

## ビルドとテスト

```
cargo build --offline --release      # このディレクトリの隣に ../unity-rs がチェックアウトされている必要がある
cargo test  --offline --release      # バンドルに依存するテストは /tmp/sm4task がないと自身をスキップする
cargo clippy --offline --all-targets -- -D warnings
cargo fmt --check
```

## 分割する理由

コアのワークスペースは、汎用の Rust Unity ライブラリのままです（bundle とテキストアセット、型付きモデル、シーングラフ、フォーマット変換）。VRChat 固有の知識はこちら側に置きます。humanoid のスロット、アバターの bundle、このパイプラインが生成する `.unitypackage` の prefab/マテリアル/テクスチャの結線がそれです。こうするとコアに VRChat の前提が増えません。こちら側も、フォーマット層に触れずに変更できます。
