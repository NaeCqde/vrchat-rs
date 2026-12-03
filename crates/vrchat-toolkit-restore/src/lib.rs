//! `unity-asset-restore`, plus VRChat's own rows in the tables it reads.
//!
//! `unity-asset-restore` knows Unity and nothing about VRChat. A `.vrca` names two things it cannot
//! place on its own: the VRChat SDK's scripts (`VRC.SDK3.Avatars.Components.VRCAvatarDescriptor`,
//! `VRC.Core.PipelineManager`, ...) and the shaders the SDK and the avatar shader packages ship
//! (`VRChat/Mobile/*`). Their GUIDs are VRChat's, so the rows live in `data/` at the root of this
//! repository rather than in `unity-asset`.
//!
//! Everything `unity-asset-restore` exports is re-exported here unchanged, so a caller needs one
//! dependency: use [`shaders`] and [`scripts`] to get the tables with VRChat's rows already
//! merged in (a name both tables spell takes VRChat's GUID), and [`Options`] / [`export`] as
//! `unity-asset-restore` documents them.
//!
//! ```no_run
//! # use unity_asset_io::Bundle;
//! # fn run(bundle: &Bundle) -> anyhow::Result<()> {
//! let options = vrchat_toolkit_restore::Options {
//!     shaders: vrchat_toolkit_restore::shaders()?,
//!     scripts: vrchat_toolkit_restore::scripts()?,
//! };
//! let exported = vrchat_toolkit_restore::export(bundle, "avatar", &options)?;
//! # Ok(())
//! # }
//! ```

use anyhow::Result;

pub use unity_asset_restore::*;

/// The shader table of `unity-asset-restore` with VRChat's rows (`VRChat/Mobile/*` and the like) merged
/// over it.
pub fn shaders() -> Result<RefMap> {
    let mut table = RefMap::bundled_shaders()?;
    table.extend(RefMap::from_json(
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/shader-map.json"
        )),
        shader_file_id(),
    )?);
    Ok(table)
}

/// The script table of `unity-asset-restore` with the VRChat SDK's scripts merged over it.
pub fn scripts() -> Result<RefMap> {
    let mut table = RefMap::bundled_scripts()?;
    table.extend(RefMap::from_json(
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/script-map.json"
        )),
        script_file_id(),
    )?);
    Ok(table)
}

/// The local file id of a compiled shader inside its `.shader` asset.
const fn shader_file_id() -> i64 {
    4_800_000
}

/// The local file id of a `MonoScript` inside the `.cs` asset it belongs to.
const fn script_file_id() -> i64 {
    11_500_000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vrc_scripts_and_shaders_are_in_the_merged_tables() {
        let shaders = shaders().unwrap();
        let scripts = scripts().unwrap();
        assert!(
            shaders.len() > 300,
            "unity-asset-restore ships the Unity ones: {}",
            shaders.len()
        );
        assert!(
            scripts.len() > 30,
            "unity-asset-restore ships the Unity ones: {}",
            scripts.len()
        );
        assert!(shaders.get("VRChat/Mobile/Standard Lite").is_some());
        assert!(scripts
            .get("VRC.SDK3.Avatars.Components.VRCAvatarDescriptor")
            .is_some());
    }

    /// The rows keep the ids measured in Unity: a shader is `4800000` inside its `.shader` asset,
    /// and a VRChat SDK script is the id of its class inside the SDK's DLL, not a `MonoScript`.
    #[test]
    fn the_vrc_rows_carry_their_own_file_ids() {
        let shaders = shaders().unwrap();
        let mobile = shaders.get("VRChat/Mobile/Standard Lite").unwrap();
        assert_eq!(mobile.file_id, shader_file_id());

        let scripts = scripts().unwrap();
        let descriptor = scripts
            .get("VRC.SDK3.Avatars.Components.VRCAvatarDescriptor")
            .unwrap();
        assert_eq!(descriptor.file_id, 542_108_242);
    }
}
