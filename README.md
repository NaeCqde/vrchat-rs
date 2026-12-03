# vrchat-rs

[English](README.en.md) | 日本語

Rust 製 Unity ツール群の VRChat 側。アバターのバンドルが Unity の各種フォーマットを超えて何を意味するか。

コアのワークスペース `/Volumes/D/work/unity-rs` に**パス指定で**依存する（`unity-io`、`unity-model`、`unity-yaml`、`unity-yaml-bridge`、`unity-package`）。パース、型付きモデル、Unity のテキストアセット、バージョンのリターゲティングはそちらに残り、このリポジトリはアバター/rig と `.unitypackage` の組み立てパイプラインだけを持つ。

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
| `vrchat package <bundle> [--out F.unitypackage] [--assets-dir DIR] [--shader-map JSON] [--script-map JSON] [--json]` | バンドルを `.unitypackage` としてエクスポートする。`--assets-dir` を付けるとプロジェクトツリー（`Assets/...` + `.meta`）も書き出す |
| `vrchat package-read <file> [--json]` | エントリ（guid、pathname、インポーター、サイズ）と構造上の問題 |
| `vrchat package-unpack <file> --out DIR [--json]` | `DIR/<guid>/{asset,asset.meta,pathname,preview.png}` を書き出す |

入力は常に UnityFS のバンドル（`.vrca .unity3d .bundle .bytes .ab`）、または標準入力の `-` である。`-` から来た入力を判別できないときは、グローバルの `--as bundle|package|json` がその形式を指定する。Unity プロジェクトのテキストアセットはコアの `unity` ツールの担当である。

## 出力契約

**標準出力はデータのみ。** そこに載るのは、ちょうど 1 つの JSON ドキュメント（`--json`）か、生成したファイルのバイト列（`--json` なしの `--out -`）のどちらかだけで、それ以外は何も載らない（末尾の改行は最大 1 つ）。**人間が読むものはすべて標準エラー出力に出す。** これはどちらのモードでも同じで、人間向けの結果テキスト、表、何を書き出したかの報告、進捗、警告、ログ行、`--help`/`--version`、そして人間向けのエラーが該当する。したがって `--json` なしでは、報告だけを行うコマンドは標準出力を空のままにし、ファイルを書き出すコマンドも `--out -` でない限り標準出力を空のままにする。

AI から呼ぶ場合: 標準出力はデータのみ（`--json` なら JSON、`--out -` ならファイルのバイト列）であり、人間が読むものはすべて標準エラー出力から読む。失敗時、標準出力は `{"error":"please read stderr"}` で、標準エラー出力にエラーオブジェクトが入る。

`--json` はグローバルである: `vrchat --json <sub> …` と `vrchat <sub> … --json` は同じコマンドになる。ドキュメントはバッファされ、失敗しうる処理をすべて終えた後に一度だけ書き出されるので、失敗しても中途半端なドキュメントが残ることはない。キーは lowerCamelCase で、ファイルを書き出すコマンドはそのファイル名を、バイト数と sha256 とともに報告する。

```sh
vrchat avatar  B.vrca --json            # {"avatarCount":1,"avatars":[{"name":…,"humanBones":[…],"skeleton":[…]}]}
vrchat package B.vrca --out F.unitypackage --json
                                        # {"bundleName":…,"totals":{…},"classes":[…],"assets":[…],"archive":{…},"references":{…}}
vrchat package-read F.unitypackage --json
                                        # {"package":…,"entries":[{"guid":…,"pathname":…,"bytes":…}],"problems":[],"skipped":…}
vrchat package-unpack F.unitypackage --out DIR --json
                                        # {"package":…,"out":…,"entryCount":2440,"entries":[{"guid":…,"pathname":…,"bytes":…,"sha256":…}]}
```

`--out -` と `--json` は同時に標準出力を占有できない。その組み合わせは使用方法のエラーになる。

### 診断

`VRCHAT_LOG` は標準エラー出力のログレベルを設定する: `off`、`error`、`warn`（既定）、`info`、`debug`（`trace` は `debug` として扱う）。ログ行は標準エラー出力に `[level] …` の形で出て、標準出力には決して出ない。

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

`--json` を付けた場合、失敗時は標準出力に 1 行だけ `{"error":"please read stderr"}` を出し、標準エラー出力に 1 つの JSON オブジェクトを出す:

```json
{"error":{"message":"reading /nope/b.vrca: No such file or directory","kind":"input","command":"avatar","hint":"check the input path"}}
```

`message` は人間向けの形式が `error: ` の後に出すのと同じテキストである。`hint` は提案があるときだけ現れる。`--json` なしでは、失敗は標準エラー出力の `error: <message>` になり、標準出力は空のままになる。

## ビルドとテスト

```
cargo build --offline --release      # このディレクトリの隣に ../unity-rs がチェックアウトされている必要がある
cargo test  --offline --release      # バンドルに依存するテストは /tmp/sm4task がないと自身をスキップする
cargo clippy --offline --all-targets -- -D warnings
cargo fmt --check
```

## 分割する理由

コアのワークスペースは汎用の Rust Unity ライブラリ（バンドルとテキストアセット、型付きモデル、シーングラフ、フォーマット変換）のままでいる。VRChat 固有の知識、つまり humanoid のスロット、アバターのバンドル、このパイプラインが生成する `.unitypackage` の prefab/マテリアル/テクスチャの結線は、こちら側に置く。そうすればコアに VRChat 前提が増えることはなく、こちら側はフォーマット層に触れずに変更できる。
