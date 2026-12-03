# `--script-map` 用データ

`script-map.json` は `unity_export::RefMap` が読む表。形式は `maps.rs` の実装に合わせて
`{"<名前>": {"guid": "<32 桁>", "fileID": <int>}}`（キー名は実装どおり `fileID`、
省略時はシェーダーが 4800000、スクリプトが 11500000）。

`Linker::script` は次を順に引く（`crates/unity-export/src/link.rs`）:

```
<assembly>:<namespace>.<class>   <assembly 名 - ".dll">:<namespace>.<class>
<namespace>.<class>              <class>
```

この表は 3 番目（完全名）で当たるように作ってある。

## 値の出どころ

`.unitypackage` は `<guid>/pathname` を持つので、**DLL の GUID はパッケージの
`.meta` から直接読める**。`fileID` は、そのアセンブリを実際に参照している
`.unity` / `.prefab` / `.asset` の中の `m_Script: {fileID: ..., guid: ...}` を数えて採った
（＝実測。推測値は 1 つも入れていない）。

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

## 表の中身（9 件、すべて実測）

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

## 入っていないもの（＝実測できなかった）

DLL 内のスクリプトの `fileID` は Unity がクラス名から決める値で、`pathname` からは読めない。
SDK・コミュニティ 83 パッケージの `.unity` / `.prefab` / `.asset` のどこにも
`m_Script` として現れないクラスは、**測る手段が無い**ので表に入れていない。
`SioPCFT-baseline.vrca` の未解決 22 クラスのうち、次の 13 はこれに当たる:

```
VRC.SDK3.Avatars.Components.VRCAvatarParameterDriver
VRC.SDK3.Avatars.Components.VRCAnimatorLayerControl
VRC.SDK3.Avatars.Components.VRCAnimatorLocomotionControl
VRC.SDK3.Avatars.Components.VRCAnimatorPlayAudio
VRC.SDK3.Avatars.Components.VRCAnimatorTemporaryPoseSpace
VRC.SDK3.Avatars.Components.VRCAnimatorTrackingControl
VRC.SDK3.Avatars.Components.VRCHeadChop
VRC.SDK3.Avatars.Components.VRCPlayableLayerControl
VRC.SDK3.Avatars.Components.VRCStation
VRC.SDK3.Dynamics.Constraint.Components.VRCParentConstraint
VRC.SDK3.Dynamics.Constraint.Components.VRCPositionConstraint
VRC.SDK3.Dynamics.Constraint.Components.VRCRotationConstraint
VRC.SDK3.Dynamics.Constraint.Components.VRCScaleConstraint
```

これらはアニメーションから実行時に生成されるコンポーネントで、SDK の
サンプルアセットにインスタンスが 1 つも無い。埋めるには、実際にそのコンポーネントを
使っている Unity プロジェクトのシーン/プレハブから `m_Script` を採るしかない。

## 更新のしかた

新しい SDK が出たら、zip を取り直して

```sh
unzip -q com.vrchat.base-X.Y.Z.zip -d base
unzip -q com.vrchat.avatars-X.Y.Z.zip -d avatars
grep -rh '^guid:' base/Runtime/VRCSDK/Plugins/*.dll.meta avatars/Runtime/VRCSDK/Plugins/*.dll.meta
grep -rh 'm_Script: {fileID' base avatars | sort | uniq -c   # 出てくる (guid, fileID) を採る
```

で照合し、値が変わっていないこと（変わらないはず）を確認してから表を足す。
