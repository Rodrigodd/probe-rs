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

    /// Microchip DSU DID chip detection information, for DIDs with the PNMID/PNDID layout.
    MicrochipDsuDid(MicrochipDsuDidDetection),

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

    /// Returns the Microchip DSU DID detection information if available.
    pub fn as_microchip_dsu_did(&self) -> Option<&MicrochipDsuDidDetection> {
        if let Self::MicrochipDsuDid(v) = self {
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

/// Microchip chip detection information when the device contains a DSU whose DID register has the
/// VER, PNMID, PNDID, MANID and FV fields, such as the PIC32CM PL10.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MicrochipDsuDidDetection {
    /// Address of the DSU DID register
    #[serde(serialize_with = "hex_u_int")]
    pub did_address: u32,

    /// DSU DID register, Part Number Mask ID (PNMID) field
    #[serde(serialize_with = "hex_u_int")]
    pub pnmid: u8,

    /// Part Number Device ID (PNDID) => Target name
    #[serde(serialize_with = "hex_keys_indexmap")]
    #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
    pub variants: IndexMap<u8, String>,
}

/// Chip detection by identification registers in memory.
///
/// It is only tried on chips whose ROM table reports the manufacturer of the family.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "UncheckedIdRegisterDetection")]
pub struct IdRegisterDetection {
    /// Part number that the ROM table must report. Any part number matches if not set.
    #[serde(serialize_with = "hex_option")]
    pub rom_table_part: Option<u16>,

    /// The registers. Each one either must hold a value or selects the target, and exactly one
    /// selects the target.
    ///
    /// The registers that must hold a value are checked in the order they are listed, and the
    /// register that selects the target is read after all of them match. A register listed first
    /// can keep the next ones from being read, e.g. on chips where reading them would fault.
    pub registers: Vec<IdRegister>,
}

impl IdRegisterDetection {
    /// Returns the registers that must hold a value, with the value.
    pub fn matches(&self) -> impl Iterator<Item = (&IdRegister, u32)> {
        self.registers
            .iter()
            .filter_map(|register| Some((register, register.value?)))
    }

    /// Returns the register that selects the target, with its register value => Target name map.
    pub fn selector(&self) -> Option<(&IdRegister, &IndexMap<u32, String>)> {
        self.registers
            .iter()
            .find_map(|register| Some((register, register.variants.as_ref()?)))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UncheckedIdRegisterDetection {
    #[serde(default)]
    rom_table_part: Option<u16>,
    registers: Vec<IdRegister>,
}

impl TryFrom<UncheckedIdRegisterDetection> for IdRegisterDetection {
    type Error = String;

    fn try_from(unchecked: UncheckedIdRegisterDetection) -> Result<Self, Self::Error> {
        let detection = IdRegisterDetection {
            rom_table_part: unchecked.rom_table_part,
            registers: unchecked.registers,
        };

        for register in &detection.registers {
            if register.value.is_some() == register.variants.is_some() {
                return Err(format!(
                    "the register at {:#x} must have either a value or variants",
                    register.address
                ));
            }
        }

        let selectors = detection
            .registers
            .iter()
            .filter(|register| register.variants.is_some())
            .count();
        if selectors != 1 {
            return Err(format!(
                "expected exactly one register with variants, found {selectors}"
            ));
        }

        Ok(detection)
    }
}

/// An identification register, which either must hold a value or selects the target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdRegister {
    /// Address of the register.
    #[serde(serialize_with = "hex_u_int")]
    pub address: u64,

    /// The value that the register must hold.
    #[serde(default, serialize_with = "hex_option")]
    pub value: Option<u32>,

    /// Register value => Target name, on the register that selects the target.
    #[serde(default, serialize_with = "serialize_variants")]
    #[serde(deserialize_with = "deserialize_variants")]
    pub variants: Option<IndexMap<u32, String>>,
}

fn serialize_variants<S: serde::Serializer>(
    variants: &Option<IndexMap<u32, String>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    struct Hex<'a>(&'a IndexMap<u32, String>);

    impl Serialize for Hex<'_> {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            hex_keys_indexmap(self.0, serializer)
        }
    }

    match variants {
        Some(variants) => serializer.serialize_some(&Hex(variants)),
        None => serializer.serialize_none(),
    }
}

fn deserialize_variants<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<IndexMap<u32, String>>, D::Error> {
    #[derive(Deserialize)]
    struct Unique(
        #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
        IndexMap<u32, String>,
    );

    Ok(Option::<Unique>::deserialize(deserializer)?.map(|unique| unique.0))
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

    fn id_register(yaml: &str) -> Result<IdRegisterDetection, yaml_serde::Error> {
        yaml_serde::from_str(yaml)
    }

    const FICR: &str = "
        rom_table_part: 0x6
        registers:
        - address: 0x10000100
          value: 0x52805
        - address: 0x10000104
          variants:
            0x41414141: ChipA
            0x41414142: ChipB";

    #[test]
    fn id_register_values() {
        let method: ChipDetectionMethod =
            yaml_serde::from_str(&format!("!IdRegister\n{FICR}")).unwrap();
        let method = method.as_id_register().unwrap();
        assert_eq!(method.rom_table_part, Some(0x6));

        let matches = method
            .matches()
            .map(|(register, value)| (register.address, value))
            .collect::<Vec<_>>();
        assert_eq!(matches, [(0x10000100, 0x52805)]);

        let (register, targets) = method.selector().unwrap();
        assert_eq!(register.address, 0x10000104);
        assert_eq!(targets[&0x41414142], "ChipB");
    }

    #[test]
    fn id_register_round_trips() {
        let method = id_register(FICR).unwrap();
        let yaml = yaml_serde::to_string(&method).unwrap();
        let round_tripped = id_register(&yaml.replace('\'', "")).unwrap();
        assert_eq!(round_tripped.registers, method.registers);
    }

    #[test]
    fn id_register_rejects_invalid_registers() {
        for (registers, error) in [
            ("{ address: 0x0 }", "either a value or variants"),
            (
                "{ address: 0x0, value: 0x1, variants: { 0x1: A } }",
                "either a value or variants",
            ),
            ("{ address: 0x0, value: 0x1 }", "exactly one register"),
            (
                "{ address: 0x0, variants: { 0x1: A } }, { address: 0x4, variants: { 0x1: B } }",
                "exactly one register",
            ),
            (
                "{ address: 0x0, variants: { 0x1: A, 0x1: B } }",
                "duplicate",
            ),
        ] {
            let result = id_register(&format!("registers: [{registers}]"));
            assert!(
                result
                    .as_ref()
                    .is_err_and(|e| e.to_string().contains(error)),
                "{registers}: {result:?}"
            );
        }
    }

    #[cfg(feature = "postcard")]
    #[test]
    fn id_register_postcard_round_trips() {
        let method = id_register(FICR).unwrap();
        let bytes = postcard::to_stdvec(&method).unwrap();
        let round_tripped: IdRegisterDetection = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(round_tripped.registers, method.registers);
    }
}
