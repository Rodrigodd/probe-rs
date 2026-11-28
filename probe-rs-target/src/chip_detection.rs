//! Chip detection information.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_with::rust::maps_duplicate_key_is_error;

use crate::serialize::{hex_keys_indexmap, hex_option, hex_u_int};

/// Vendor-specific chip detection information.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ChipDetectionMethod {
    /// Chip detection by identification registers in memory.
    IdRegister(IdRegisterDetection),

    /// Microchip ATSAM chip detection information.
    AtsamDsu(AtsamDsuDetection),

    /// Espressif chip detection information.
    Espressif(EspressifDetection),

    /// Nordic Semiconductor FICR CONFIGID-based chip detection information.
    NordicConfigId(NordicConfigIdDetection),

    /// Nordic Semiconductor FICR INFO-based chip detection information.
    NordicFicrInfo(NordicFicrDetection),

    /// Infineon XMC4000 SCU chip detection information.
    InfineonXmcScu(InfineonXmcScuDetection),

    /// Infineon PSOC silicon ID chip detection information.
    InfineonPsocSiid(InfineonPsocSiidDetection),

    /// Renesas RA chip detection information.
    RenesasPnr(RenesasPnrDetection),

    /// WCH-Link probe-firmware-based chip detection.
    WchLink(WchLinkDetection),

    /// NXP MCXA SYSCON identification registers.
    NxpMcxa(NxpMcxaDetection),

    /// Wuhan Xinyuan CW32 factory digital-signature detection.
    Cw32Signature(Cw32SignatureDetection),

    /// Texas Instruments ICEPick and FCFG1 USER_ID chip detection information.
    TiIcepick(TiIcepickDetection),

    /// Texas Instruments CFG-AP chip detection information.
    TiCfgAp(TiCfgApDetection),
}

impl ChipDetectionMethod {
    /// Returns the identification register detection information if available.
    pub fn as_id_register(&self) -> Option<&IdRegisterDetection> {
        if let Self::IdRegister(v) = self {
            Some(v)
        } else {
            None
        }
    }

    /// Returns the ATSAM detection information if available.
    pub fn as_atsam_dsu(&self) -> Option<&AtsamDsuDetection> {
        if let Self::AtsamDsu(v) = self {
            Some(v)
        } else {
            None
        }
    }

    /// Returns the Espressif detection information if available.
    pub fn as_espressif(&self) -> Option<&EspressifDetection> {
        if let Self::Espressif(v) = self {
            Some(v)
        } else {
            None
        }
    }

    /// Returns the Nordic CONFIGID detection information if available.
    pub fn as_nordic_configid(&self) -> Option<&NordicConfigIdDetection> {
        if let Self::NordicConfigId(v) = self {
            Some(v)
        } else {
            None
        }
    }

    /// Returns the Nordic FICR detection information if available.
    pub fn as_nordic_ficr(&self) -> Option<&NordicFicrDetection> {
        if let Self::NordicFicrInfo(v) = self {
            Some(v)
        } else {
            None
        }
    }

    /// Returns the Infineon XMC SCU detection information if available.
    pub fn as_infineon_xmc_scu(&self) -> Option<&InfineonXmcScuDetection> {
        if let Self::InfineonXmcScu(v) = self {
            Some(v)
        } else {
            None
        }
    }

    /// Returns the Infineon PSOC silicon ID detection information if available.
    pub fn as_infineon_psoc_siid(&self) -> Option<&InfineonPsocSiidDetection> {
        if let Self::InfineonPsocSiid(v) = self {
            Some(v)
        } else {
            None
        }
    }

    /// Returns the Renesas detection information if available.
    pub fn as_renesas_pnr(&self) -> Option<&RenesasPnrDetection> {
        if let Self::RenesasPnr(v) = self {
            Some(v)
        } else {
            None
        }
    }

    /// Returns the WCH-Link detection information if available.
    pub fn as_wch_link(&self) -> Option<&WchLinkDetection> {
        if let Self::WchLink(v) = self {
            Some(v)
        } else {
            None
        }
    }

    /// Returns the CW32 signature detection information if available.
    pub fn as_cw32_signature(&self) -> Option<&Cw32SignatureDetection> {
        if let Self::Cw32Signature(v) = self {
            Some(v)
        } else {
            None
        }
    }
}

/// Chip detection by identification registers in memory, read through access port 0.
///
/// It is only tried on chips whose ROM table reports the manufacturer of the family.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdRegisterDetection {
    /// Part number that the ROM table must report. Any part number matches if not set.
    #[serde(default, serialize_with = "hex_option")]
    pub rom_table_part: Option<u16>,

    /// Registers that must hold the given values before `variant` is read.
    #[serde(default)]
    pub matches: Vec<IdRegisterMatch>,

    /// The register field that selects the target.
    pub variant: IdRegister,

    /// `variant` field value => Target name.
    #[serde(serialize_with = "hex_keys_indexmap")]
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub variants: IndexMap<u32, String>,
}

/// A field of an identification register.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdRegister {
    /// Address of the register.
    #[serde(serialize_with = "hex_u_int")]
    pub address: u64,

    /// Access width of the register, 32 bits if not set.
    #[serde(default)]
    pub width: Option<RegisterWidth>,

    /// The bits of the field, all bits if not set.
    #[serde(default, serialize_with = "hex_option")]
    pub mask: Option<u32>,
}

impl IdRegister {
    /// Returns the field of the register `value`, shifted down to bit 0.
    pub fn field(&self, value: u32) -> u32 {
        let mask = self.mask.unwrap_or(u32::MAX);
        (value & mask)
            .checked_shr(mask.trailing_zeros())
            .unwrap_or(0)
    }
}

/// An identification register field that must hold a value.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdRegisterMatch {
    /// Address of the register.
    #[serde(serialize_with = "hex_u_int")]
    pub address: u64,

    /// Access width of the register, 32 bits if not set.
    #[serde(default)]
    pub width: Option<RegisterWidth>,

    /// The bits that are compared, all bits if not set.
    #[serde(default, serialize_with = "hex_option")]
    pub mask: Option<u32>,

    /// The expected value of the masked bits, not shifted.
    #[serde(serialize_with = "hex_u_int")]
    pub value: u32,
}

impl IdRegisterMatch {
    /// Whether the register `value` holds the expected bits.
    pub fn matches(&self, value: u32) -> bool {
        value & self.mask.unwrap_or(u32::MAX) == self.value
    }
}

/// The access width of a register, in bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum RegisterWidth {
    /// 8 bits
    U8,
    /// 16 bits
    U16,
    /// 32 bits
    U32,
}

impl TryFrom<u8> for RegisterWidth {
    type Error = String;

    fn try_from(bits: u8) -> Result<Self, Self::Error> {
        match bits {
            8 => Ok(Self::U8),
            16 => Ok(Self::U16),
            32 => Ok(Self::U32),
            _ => Err(format!(
                "unsupported register width {bits}, expected 8, 16 or 32"
            )),
        }
    }
}

impl From<RegisterWidth> for u8 {
    fn from(width: RegisterWidth) -> Self {
        match width {
            RegisterWidth::U8 => 8,
            RegisterWidth::U16 => 16,
            RegisterWidth::U32 => 32,
        }
    }
}

/// Microchip ATSAM chip detection information when the device contains a DSU.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AtsamDsuDetection {
    /// DSU DID register, Processor field
    pub processor: u8,

    /// DSU DID register, Family field
    pub family: u8,

    /// DSU DID register, Series field
    pub series: u8,

    /// Devsel => Target field value
    #[serde(serialize_with = "hex_keys_indexmap")]
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub variants: IndexMap<u8, String>,
}

/// Espressif chip detection information.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EspressifDetection {
    /// Debug module IDCODE
    #[serde(serialize_with = "hex_u_int")]
    pub idcode: u32,

    /// Address of the magic chip value
    #[serde(serialize_with = "hex_u_int")]
    pub magic_address: u32,

    /// Magic chip value => Target name.
    ///
    /// Can be empty if the IDCODE is chip-unique and the family has a single variant.
    #[serde(serialize_with = "hex_keys_indexmap")]
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub variants: IndexMap<u32, String>,
}

/// Nordic FICR CONFIGID-based chip detection information.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NordicConfigIdDetection {
    /// FICR CONFIGID address
    #[serde(serialize_with = "hex_u_int")]
    pub configid_address: u32,

    /// CONFIGID.HWID => Target name.
    #[serde(serialize_with = "hex_keys_indexmap")]
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub hwid: IndexMap<u32, String>,
}

/// Nordic FICR INFO-based chip detection information.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NordicFicrDetection {
    /// FICR INFO.PART address
    #[serde(serialize_with = "hex_u_int")]
    pub part_address: u32,

    /// FICR INFO.VARIANT address
    #[serde(serialize_with = "hex_u_int")]
    pub variant_address: u32,

    /// The value of INFO.PART
    #[serde(serialize_with = "hex_u_int")]
    pub part: u32,

    /// INFO.VARIANT => Target name.
    #[serde(serialize_with = "hex_keys_indexmap")]
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub variants: IndexMap<u32, String>,
}

/// Infineon XMC4000 SCU chip detection information.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InfineonXmcScuDetection {
    /// Chip partid
    #[serde(serialize_with = "hex_u_int")]
    pub part: u16,

    /// SCU_IDCHIP register value, bits \[19:4\]
    #[serde(serialize_with = "hex_u_int")]
    pub scu_id: u32,

    /// Flash size in kB => Target name.
    // Intentionally not hex-keyed, sizes look better in decimal.
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub variants: IndexMap<u32, String>,
}

/// Infineon PSOC SIID chip detection information.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InfineonPsocSiidDetection {
    /// Chip family ID
    #[serde(serialize_with = "hex_u_int")]
    pub family_id: u16,

    /// Silicon ID => Target name.
    #[serde(serialize_with = "hex_keys_indexmap")]
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub silicon_ids: IndexMap<u16, String>,
}

/// Renesas RA chip detection information.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenesasPnrDetection {
    /// Part number from `TARGETID`
    #[serde(serialize_with = "hex_u_int")]
    pub target_id: u16,

    /// `true` if the part number is stored with the last character at the lowest address.
    #[serde(default)]
    pub reverse_string: bool,

    /// Location of the first MCU part number register
    /// <https://en-support.renesas.com/knowledgeBase/21397541>
    #[serde(serialize_with = "hex_u_int")]
    pub mcu_pn_base: u32,
}

/// WCH-Link probe-firmware-based chip detection information.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WchLinkDetection {
    /// Mask applied to the probe's `chip_id` before lookup.
    #[serde(serialize_with = "hex_u_int")]
    pub mask: u32,

    /// `(chip_id & mask)` => Target name.
    #[serde(serialize_with = "hex_keys_indexmap")]
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub variants: IndexMap<u32, String>,

    /// Optional post-attach SRAM/CODE split lookup keyed by `(chip_id & mask)`.
    /// Resolves a WCH variant whose code/RAM partition is OB-configurable.
    #[serde(default)]
    #[serde(serialize_with = "hex_keys_indexmap")]
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub ob_code_ram_splits: IndexMap<u32, ObCodeRamSplit>,
}

/// Per-`chip_id` SRAM/CODE split table — read one OB byte over the debug
/// interface and look the masked value up to pick the right variant.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObCodeRamSplit {
    /// Flash address of the OB byte to read.
    #[serde(serialize_with = "hex_u_int")]
    pub address: u64,

    /// Bitmask applied to the read byte before lookup.
    #[serde(serialize_with = "hex_u_int")]
    pub mask: u8,

    /// `(read_byte & mask)` => Target name.
    #[serde(serialize_with = "hex_keys_indexmap")]
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub variants: IndexMap<u8, String>,
}

/// NXP MCXA chip detection using the SYSCON JTAG_ID and DEVICE_TYPE registers.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NxpMcxaDetection {
    /// Address of SYSCON.JTAG_ID. DEVICE_TYPE is the following 32-bit register.
    #[serde(serialize_with = "hex_u_int")]
    pub register_address: u32,

    /// Expected JTAG_ID, excluding its revision field (bits 31:28).
    #[serde(serialize_with = "hex_u_int")]
    pub jtag_id: u32,

    /// DEVICE_TYPE.DEVICE_TYPE_NUM (bits 15:0) => Target name.
    #[serde(serialize_with = "hex_keys_indexmap")]
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub variants: IndexMap<u16, String>,
}

/// Wuhan Xinyuan (CMSemicon) CW32 chip detection via the factory
/// digital-signature region.
///
/// Every CW32 device stores an ASCII part-number string (plus pin count,
/// flash/RAM sizes and a UID) in a factory-programmed signature region
/// (ROM_Factory), readable through the standard debug port. The signature
/// base differs per series; layouts come from the vendor SDK's
/// `cw32xx_digitalsign.h`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cw32SignatureDetection {
    /// Address of the ASCII part-number string.
    #[serde(serialize_with = "hex_u_int")]
    pub type_address: u32,

    /// Part-number prefix => target name, checked in declaration order.
    ///
    /// Part numbers carry a package suffix (e.g. `CW32L012C8T6`), so a
    /// prefix can be either an exact variant name or the series name when
    /// the family maps the whole series onto a single target.
    pub variants: IndexMap<String, String>,
}

/// Texas Instruments chip detection information for chips behind an ICEPick JTAG router.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TiIcepickDetection {
    /// ICEPick ID code, without its version field (bits 31:28).
    #[serde(serialize_with = "hex_u_int")]
    pub icepick_id: u32,

    /// FCFG1 USER_ID matches, checked in declaration order. The first target also selects the
    /// debug sequence that reaches the chip.
    pub variants: Vec<TiUserIdVariant>,
}

/// A target that matches the FCFG1 USER_ID register.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TiUserIdVariant {
    /// USER_ID bits compared to `value`. 0 matches any USER_ID.
    #[serde(default, serialize_with = "hex_u_int")]
    pub mask: u32,

    /// Expected USER_ID bits.
    #[serde(default, serialize_with = "hex_u_int")]
    pub value: u32,

    /// Target name.
    pub target: String,
}

/// Texas Instruments chip detection information from the CFG-AP PARTID register.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TiCfgApDetection {
    /// PARTID variant and part fields (bits 23:0) => Target name.
    #[serde(serialize_with = "hex_keys_indexmap")]
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub variants: IndexMap<u32, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_register_fields() {
        let method: ChipDetectionMethod = yaml_serde::from_str(
            "!IdRegister
            matches:
            - { address: 0x41002120, mask: 0x0ff00fff, value: 0x0ba00053 }
            variant: { address: 0x41002120, width: 32, mask: 0x000ff000 }
            variants: { 0xa: Chip }",
        )
        .unwrap();
        let method = method.as_id_register().unwrap();

        let did = 0x0ba0_a053;
        assert!(method.matches[0].matches(did));
        assert!(!method.matches[0].matches(0x0bb0_a053));
        assert_eq!(method.variant.field(did), 0xa);
    }

    #[test]
    fn id_register_rejects_unsupported_width() {
        let method = yaml_serde::from_str::<IdRegister>("{ address: 0x0, width: 24 }");
        assert!(method.is_err());
    }
}
