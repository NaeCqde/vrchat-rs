# VRChat の対応表

`vrchat-toolkit-restore` が `include_str!` で読み、`unity-asset-restore` の表に**重ねる**データです
(同じ名前はこちらの値が勝ち、書いていない名前は `unity-asset` の `data/` のまま)。

- `script-map.json` — VRChat SDK のスクリプト型と、BOOTH アセット同梱の `.cs` 型 → `{guid, fileID}`(37 件)
- `shader-map.json` — `VRChat/Mobile/*` などのシェーダ名 → `{guid, fileID}`(17 件)

形式は `unity-asset-restore` の `RefMap::from_json`(`crates/unity-asset-restore/src/maps.rs`)に合わせて
`{"<名前>": {"guid": "<32 桁>", "fileID": <int>}}`。省略時の `fileID` はシェーダが 4800000、
スクリプトが 11500000 ですが、この 2 つのファイルは**値を明示**しています(SDK のクラスは
`MonoScript` ではなく DLL 内のクラス id なので 11500000 ではありません)。

`vrchat-toolkit package` / `vrchat-toolkit restore` は `vrchat-toolkit-restore::shaders()` と `scripts()` で
この 2 つを重ねた表を既定で使います。`--shader-map` / `--script-map` を渡すと、その上にさらに重ねます。

---

## スクリプト表(`script-map.json`)

## 値の出どころ

`.unitypackage` は `<guid>/pathname` を持つので、**DLL の GUID はパッケージの
`.meta` から直接読める**。`fileID` は、そのアセンブリを実際に参照している
`.unity` / `.prefab` / `.asset` の中の `m_Script: {fileID: ..., guid: ...}` を数えて採った
（＝実測。推測値は 1 つも入れていない）。そんなファイルに一度も出てこない 13 クラスは、
SDK を入れた Unity でコンポーネントを付けて測った（「Unity で測った 13 クラス」の節）。

- 取得元（一次情報）: `https://vrchat.github.io/packages/index.json`（公式 VPM リポジトリ "Official"）
  から辿れる GitHub Releases。docs の「現在の推奨」は
  `https://creators.vrchat.com/releases/release-3-10-6`（SDK **3.10.6**、Unity 2022.3）。
- 取得したパッケージ: `com.vrchat.base-3.10.6.zip` と `com.vrchat.avatars-3.10.6.zip`
  ```
  https://github.com/vrchat/packages/releases/download/3.10.6/com.vrchat.base-3.10.6.zip
  https://github.com/vrchat/packages/releases/download/3.10.6/com.vrchat.avatars-3.10.6.zip
  ```
  （docs が示す `https://packages.vrchat.com/...` は 2026-12-03 時点で HTTP 522 を返したため、
   同じ VPM インデックスが指す GitHub Releases から取得した）
- ローカルの VCC キャッシュ（`~/.local/share/VRChatCreatorCompanion/Repos/`）にあった
  3.7.6 / 3.8.0 / 3.8.1 / 3.8.2 と、そこにあるコミュニティ製 83 パッケージも照合に使った。
  **アセンブリの GUID は 3.8.2 と 3.10.6 で 12 本すべて一致**し、`fileID` も一致した
  （バージョン間で安定していることの実測）。

## 表の中身（DLL の 22 件はすべて実測、`.cs` の 15 件は 2026-12-05 に追加）

| クラス | アセンブリ | アセンブリ GUID | fileID | 実測元の例 |
|---|---|---|---|---|
| `VRC.SDK3.Avatars.Components.VRCAvatarDescriptor` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | 542108242 | 3.10.6 `Samples/Dynamics/Robot Avatar/*.unity` |
| `VRC.SDK3.Avatars.Components.VRCSpatialAudioSource` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | 1610797297 | 同上 |
| `VRC.SDK3.Avatars.ScriptableObjects.VRCExpressionsMenu` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | -340790334 | `Samples/AV3 Demo Assets/Expressions Menu/DefaultExpressionsMenu.asset` |
| `VRC.SDK3.Avatars.ScriptableObjects.VRCExpressionParameters` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | -1506855854 | `Samples/AV3 Demo Assets/Expressions Menu/DefaultExpressionParameters.asset` |
| `VRC.SDK3.Dynamics.PhysBone.Components.VRCPhysBone` | VRC.SDK3.Dynamics.PhysBone.dll | `2a2c05204084d904aa4945ccff20d8e5` | 1661641543 | 3.10.6 Robot Avatar、コミュニティ 45 箇所 |
| `VRC.SDK3.Dynamics.PhysBone.Components.VRCPhysBoneCollider` | VRC.SDK3.Dynamics.PhysBone.dll | `2a2c05204084d904aa4945ccff20d8e5` | -1631200402 | 同上 |
| `VRC.SDK3.Dynamics.Contact.Components.VRCContactReceiver` | VRC.SDK3.Dynamics.Contact.dll | `80f1b8067b0760e4bb45023bc2e9de66` | -1450912254 | 3.10.6 Robot Avatar |
| `VRC.SDK3.Dynamics.Contact.Components.VRCContactSender` | VRC.SDK3.Dynamics.Contact.dll | `80f1b8067b0760e4bb45023bc2e9de66` | -802764141 | nadena.dev.modular-avatar `Samples/ClapSample.prefab`（3.10.6 同梱サンプルには無し） |
| `VRC.Core.PipelineManager` | VRCCore-Editor.dll | `4ecd63eff847044b68db9453ce219299` | -1427037861 | 3.10.6 Robot Avatar |
| `VRC.SDK3.Avatars.Components.VRCAvatarParameterDriver` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | -706344726 | Unity で測定（下記）: animator の state に付けて `.controller` |
| `VRC.SDK3.Avatars.Components.VRCAnimatorLayerControl` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | -1936262289 | 同上 |
| `VRC.SDK3.Avatars.Components.VRCAnimatorLocomotionControl` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | -453519674 | 同上 |
| `VRC.SDK3.Avatars.Components.VRCAnimatorPlayAudio` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | 1859411423 | 同上 |
| `VRC.SDK3.Avatars.Components.VRCAnimatorTemporaryPoseSpace` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | 141706016 | 同上 |
| `VRC.SDK3.Avatars.Components.VRCAnimatorTrackingControl` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | -646210727 | 同上 |
| `VRC.SDK3.Avatars.Components.VRCPlayableLayerControl` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | 1852460640 | 同上 |
| `VRC.SDK3.Avatars.Components.VRCStation` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | 120943834 | Unity で測定: GameObject に付けて `.prefab` |
| `VRC.SDK3.Avatars.Components.VRCHeadChop` | VRCSDK3A.dll | `67cc4cb7839cd3741b63733d5adf0442` | -1888410255 | 同上 |
| `VRC.SDK3.Dynamics.Constraint.Components.VRCParentConstraint` | VRC.SDK3.Dynamics.Constraint.dll | `58e2f01a24261a14cb82e6d3399e8b16` | 575728033 | 同上 |
| `VRC.SDK3.Dynamics.Constraint.Components.VRCPositionConstraint` | VRC.SDK3.Dynamics.Constraint.dll | `58e2f01a24261a14cb82e6d3399e8b16` | 1116338486 | 同上 |
| `VRC.SDK3.Dynamics.Constraint.Components.VRCRotationConstraint` | VRC.SDK3.Dynamics.Constraint.dll | `58e2f01a24261a14cb82e6d3399e8b16` | 1788371120 | 同上 |
| `VRC.SDK3.Dynamics.Constraint.Components.VRCScaleConstraint` | VRC.SDK3.Dynamics.Constraint.dll | `58e2f01a24261a14cb82e6d3399e8b16` | 41250163 | 同上 |

アセンブリ GUID の全 12 本（未使用分も含む）:

```
SDKBase-Legacy                3d5d4d6a234c8bf47a3b99f4580f9f76
VRC.Dynamics                  cdfe97a8253414b4bb5dd295880489bd
VRC.SDK3.Dynamics.Constraint  58e2f01a24261a14cb82e6d3399e8b16
VRC.SDK3.Dynamics.Contact     80f1b8067b0760e4bb45023bc2e9de66
VRC.SDK3.Dynamics.PhysBone    2a2c05204084d904aa4945ccff20d8e5
VRC.Utility                   36a780ff1cab41e429e89d185a72b6d4
VRCCore-Editor                4ecd63eff847044b68db9453ce219299
VRCCore-Standalone            b0e1c0f72d838fe49bfe88b987a471bd
VRCSDKBase-Editor             dc5cab6c932db3247aab9f50c5f3bd5f
VRCSDKBase                    db48663b319a020429e3b1265f97aff1
VRCSDK3A-Editor               ed88f634f22f87443b6d34bb57c93fbe
VRCSDK3A                      67cc4cb7839cd3741b63733d5adf0442
```

## Unity で測った 13 クラス（2026-12-03）
DLL 内のスクリプトの `fileID` は `pathname` からは読めず、Unity がクラス名から決める値。
SDK・コミュニティ 83 パッケージの `.unity` / `.prefab` / `.asset` に `m_Script` として
現れなかったクラス（実行時にアニメーション側から生成されるもの）は、**SDK を入れた
Unity でそのコンポーネントを実際に付け、Unity が書いた YAML から読む**ことで測った。
3.10.4 / 3.10.6 のサンプルでは、このうち `VRCAnimatorTrackingControl`、
`VRCPlayableLayerControl`、`VRCAnimatorTemporaryPoseSpace`、`VRCAnimatorPlayAudio` の
4 クラスが `.controller` の `m_Script` に現れ、下の表の値と一致する。

- SDK: `com.vrchat.base` + `com.vrchat.avatars` の **3.10.6**（2026-10-30 公開）。
  - 一次情報: 公式 VPM インデックス `https://vrchat.github.io/packages/index.json` の
    両パッケージの最新安定版が 3.10.6（`3.11.0-beta.2` はベータ）。
  - 一次情報: `https://creators.vrchat.com/releases/release-3-10-6` が
    「SDK Version 3.10.6」「この SDK は今も Unity 2022.3 を使う。Unity 6 に上げるな」と明記。
- 導入方法: Windows の VPM キャッシュ
  `C:\Users\qwo\AppData\Local\VRChatCreatorCompanion\Repos\com.vrchat.{base,avatars}\vrc-get-com.vrchat.*-3.10.6.zip`
  を展開し、探索用プロジェクト `C:\Users\qwo\u6proj` の `Packages/com.vrchat.base` と
  `Packages/com.vrchat.avatars` に**埋め込みパッケージ**として置いた（`manifest.json` の
  編集は不要。アセンブリの `.meta` はパッケージ同梱のものがそのまま使われるので GUID も公式のまま）。
- 測定スクリプト: `Assets/Editor/Probe3.cs` を batchmode（`-executeMethod Probe3.Run`）で実行。
  - `Component` 派生（Constraints 4、`VRCStation`、`VRCHeadChop`）: `GameObject` に
    `AddComponent` → `PrefabUtility.SaveAsPrefabAsset` → 保存された `.prefab` の
    `m_Script: {fileID, guid}` を読む。
  - `StateMachineBehaviour` 派生（`VRCAnimator*` 6 と `VRCAvatarParameterDriver`）:
    `AnimatorController.CreateAnimatorControllerAtPath` → state に
    `AddStateMachineBehaviour(Type)` → 保存された `.controller` の `m_Script` を読む。
  - どちらも Unity が書いた YAML をそのまま読み、推測値は入れていない。
- 実行環境: **Unity 6000.0.67f1**（SDK の対応は 2022.3。Unity 6 でも同じ値が出た）。
  - SDK **3.10.4 と 3.10.6 で 13 件すべて同一**の `(guid, fileID)`。
  - 方法の裏取り: 既に表にあった 7 クラス（`PipelineManager`、`VRCAvatarDescriptor`、
    `VRCSpatialAudioSource`、`VRCContactReceiver`、`VRCContactSender`、`VRCPhysBone`、
    `VRCPhysBoneCollider`）も同じ方法で測り直し（`Probe4.cs`）、**実プロジェクトの YAML から
    採った値と 20/20 一致**した。`VRCExpressionsMenu` / `VRCExpressionParameters` は
    `ScriptableObject` なのでコンポーネントには付けられず、この方法の対象外
    （表の値は従来どおり実アセットの `m_Script` から）。
- **測れなかった型: 0 件**（13 件すべて測定済み）。

## パッケージ同梱のスクリプト 15 件（2026-12-05）

BOOTH で買ったアセットの `.unitypackage` に入っていた**コンパイル前の `.cs`** から採った 15 件。
DLL ではなく個別の `.cs` なので、`fileID` は Unity が `.cs` に振る固定値 **11500000**で、
GUID はパッケージの `<guid>/asset.meta` の `guid:` をそのまま使った（導出なし）。

- 名前は「`namespace` 宣言 + `class` 宣言」から組み立てた。`namespace` の無い型はクラス名のみ。
- 表の 1〜22 行目（DLL の実測値）とは**キーが重ならない**ことを確認済み。重なった場合に
  DLL の行を `.cs` の行で上書きしないよう、追加は `setdefault`（既存優先）で行った。
- この 15 件は**検証バンドルの未解決スクリプトを狙って入れたものではない**。
  `SioPCFT-baseline.vrca` の未解決スクリプトは、この追加の前から 0 件。
  買ったアセットを `vrchat-toolkit restore` するときの取りこぼしを減らすための先回り。

出典: 手元の `/Volumes/D/assets/booth`（60 個の `.unitypackage`、4.1GB）。
`tar -xzf` で展開し、`<guid>/pathname` が `.cs` で終わるものについて
`<guid>/asset`（＝ソース本体）と `<guid>/asset.meta`（＝`guid:`）を読んだだけ。

## 入れていないもの（＝実測できなかった）

`SioPCFT-baseline.vrca` の未解決 22 クラスは 22 件すべてこの表に入っている。
一般には、SDK にインスタンスが無く Unity で付けることもできない型（`ScriptableObject` を
アセットとして保存しないもの、エディタ専用の型など）は、引き続きこの表に入れられない。

## 検証（実バンドルでの未解決件数）

`SioPCFT-baseline.vrca` を同じバイナリで `--script-map` 付きで書き出した結果:

| 表 | `unresolvedScript` のクラス数 | `unresolvedScript[].count` の合計 | 出力 `.unitypackage` のバイト数 |
|---|---|---|---|
| 9 件（この表の 13 件を入れる前） | 13 | 1170 | 202189161 |
| 22 件（13 件を入れた後） | **0** | **0** | 202220251 |

書き出した `.unitypackage` 側でも、`MonoBehaviour` 1298 個すべてに `m_Script` が付いた
（13 件を入れる前は 45 個のみ）。未解決のクラス名は `VRCParentConstraint` など
`m_AssemblyName` / `m_Namespace` / `m_ClassName` を持つ MonoScript 由来なので、
バンドルのクラスが 1 つ残らず引けるようになったことになる。

（`count` はリンク処理が数えた参照の延べ数で、書き出す `MonoBehaviour` の個数（1298）とは一致しない。）

## 更新のしかた

新しい SDK が出たら、zip を取り直して

```sh
unzip -q com.vrchat.base-X.Y.Z.zip -d base
unzip -q com.vrchat.avatars-X.Y.Z.zip -d avatars
grep -rh '^guid:' base/Runtime/VRCSDK/Plugins/*.dll.meta avatars/Runtime/VRCSDK/Plugins/*.dll.meta
grep -rh 'm_Script: {fileID' base avatars | sort | uniq -c   # 出てくる (guid, fileID) を採る
```

で照合し、値が変わっていないこと（変わらないはず）を確認してから表を足す。

表に無いクラス（＝同梱アセットにインスタンスが無いクラス）は、SDK を入れた Unity で測る:

1. プロジェクトの `Packages/` に `com.vrchat.base` と `com.vrchat.avatars` を展開して置く。
2. `Assets/Editor/` に、対象の型を `Type.GetType("<完全名>")`（無ければアセンブリを
   `Assembly.LoadFrom`）で引き、`AddComponent`（`StateMachineBehaviour` なら animator の
   state に `AddStateMachineBehaviour`）して `.prefab` / `.controller` として保存する
   エディタスクリプトを置く。
3. `Unity.exe -batchmode -quit -projectPath <proj> -executeMethod <Class>.Run -logFile <log>`
   で実行し、保存されたアセットの `m_Script: {fileID, guid}` を読む。

---


---

# `shader-map.json`(VRChat の行)

`VRChat/Mobile/*` 14 件、`VRChat/Sprites/*` 2 件、`VRChat/Panosphere` の 1 件は、
SDK 3.10.6 の zip の `.shader.meta` の `guid:` と、`.shader` の先頭の `Shader "<name>"` 宣言を
突き合わせて採りました。

- 取得元: https://github.com/vrchat/packages/releases/download/3.10.6/com.vrchat.avatars-3.10.6.zip
- `fileID` はすべて 4800000(`.shader` の本体オブジェクト)
- SDK 同梱のプラグイン 2 件(`FX/MirrorReflection`、`Video/RealtimeEmissiveGamma`)は
  https://github.com/vrchat/packages/releases/download/3.10.6/com.vrchat.base-3.10.6.zip の
  `.shader.meta` から採りました。この 2 件も `fileID` は 4800000 です。

`VRChat/Mobile/Standard Lite` / `Toon Standard` / `Toon Standard (Outline)` は、以前は
「未測定」でしたが、この突き合わせで確定しました(2026-12-03)。

## 検証

`SioPCFT-baseline.vrca` を `vrchat-toolkit restore` で書き出すと、未解決シェーダは
`RedNightWorks/NadeShadow` と `SuperNekoya/OpenLitRKS` の 2 件だけになります(どちらも
`unity-asset` の `data/shader-map.json` に入っていて、BOOTH の `.unitypackage` から採ったもの)。
`VRChat/*` の行をここから外すと 17 件が未解決として報告されます。
