//! Fixed identities (docs/02 §1). NEVER change after the first public release.

/// TIP CLSID {97364E8A-D6FB-4FA6-874E-4EFBD7765CB3}
pub const CLSID_TIP: u128 = 0x97364E8A_D6FB_4FA6_874E_4EFBD7765CB3;
/// Profile GUID {97882F40-77F6-4972-A6EA-F71397876532}
pub const GUID_PROFILE: u128 = 0x97882F40_77F6_4972_A6EA_F71397876532;
/// Display attribute: composing preview {D31CA71E-E49C-4122-A5F5-57B460431415}
pub const GUID_DISPLAY_ATTR_INPUT: u128 = 0xD31CA71E_E49C_4122_A5F5_57B460431415;
/// Display attribute: tashkeel editing {2FA1C9A8-4651-489D-AC38-3B3F432A255D}
pub const GUID_DISPLAY_ATTR_TASHKEEL: u128 = 0x2FA1C9A8_4651_489D_AC38_3B3F432A255D;
/// Private compartment: engine mode {924092C0-D44A-40C3-B31F-F30B76614317}
pub const GUID_COMPARTMENT_MODE: u128 = 0x924092C0_D44A_40C3_B31F_F30B76614317;
/// Preserved key: Arabic/Latin toggle {108107EC-B6D2-441E-9F4F-F85BE61148F6}
pub const GUID_PRESERVED_TOGGLE: u128 = 0x108107EC_B6D2_441E_9F4F_F85BE61148F6;
/// MSI UpgradeCode {CE1FD4C5-6749-4C67-ABF9-25913CBF3712} (used by installer/, kept here for one source of truth)
pub const MSI_UPGRADE_CODE: u128 = 0xCE1FD4C5_6749_4C67_ABF9_25913CBF3712;
/// Reserved (reconversion function provider) {07F0CC02-EA45-45B2-8330-007A1BB6742E}
pub const GUID_RESERVED_RECONVERSION: u128 = 0x07F0CC02_EA45_45B2_8330_007A1BB6742E;

/// Profile description shown by Windows.
pub const PROFILE_DESCRIPTION: &str = "Kanmli";

/// The single LANGID the profile is registered under (docs/02 §2.1, Owner decision O10):
/// ar-SA. Users see exactly one entry, "Arabic (Saudi Arabia) · Kanmli"; dialects are an engine
/// concern, never a user-visible keyboard choice.
pub const LANGID: u16 = 0x0401;

/// Every Arabic LANGID an earlier dev build registered the profile under. Registration no longer
/// uses these; `DllUnregisterServer` removes the profile from all of them so old installs are cleaned.
pub const LEGACY_LANGIDS: [u16; 16] = [
    0x0401, 0x0801, 0x0C01, 0x1001, 0x1401, 0x1801, 0x1C01, 0x2001, 0x2401, 0x2801, 0x2C01, 0x3001,
    0x3401, 0x3801, 0x3C01, 0x4001,
];

/// `dwExtraInfo` tag for keys we re-inject (docs/02 §5.3): "KNML".
pub const REINJECT_MAGIC: usize = 0x4B4E_4D4C;

/// Format a GUID as registry text `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}`.
pub fn guid_string(g: u128) -> String {
    let h = format!("{g:032X}");
    format!(
        "{{{}-{}-{}-{}-{}}}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guid_text_matches_docs() {
        assert_eq!(
            guid_string(CLSID_TIP),
            "{97364E8A-D6FB-4FA6-874E-4EFBD7765CB3}"
        );
        assert_eq!(
            guid_string(GUID_PROFILE),
            "{97882F40-77F6-4972-A6EA-F71397876532}"
        );
        let docs = include_str!("../../../docs/02-tsf-integration.md");
        for g in [
            CLSID_TIP,
            GUID_PROFILE,
            GUID_DISPLAY_ATTR_INPUT,
            GUID_DISPLAY_ATTR_TASHKEEL,
            GUID_COMPARTMENT_MODE,
            GUID_PRESERVED_TOGGLE,
            MSI_UPGRADE_CODE,
            GUID_RESERVED_RECONVERSION,
        ] {
            assert!(
                docs.contains(&guid_string(g)),
                "{} missing from docs/02 §1",
                guid_string(g)
            );
        }
        assert_eq!(LANGID & 0x3FF, 0x01); // LANG_ARABIC
        assert!(LEGACY_LANGIDS.iter().all(|l| l & 0x3FF == 0x01));
        assert!(LEGACY_LANGIDS.contains(&LANGID));
    }
}
