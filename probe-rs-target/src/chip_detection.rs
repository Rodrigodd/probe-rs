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
    pub fn matches(&self) -> impl Iterator<Item = (&IdRegister, &RegisterPattern)> {
        self.registers
            .iter()
            .filter_map(|register| Some((register, register.value.as_ref()?)))
    }

    /// Returns the register that selects the target, with its register value => Target name map.
    pub fn selector(&self) -> Option<(&IdRegister, &IndexMap<RegisterPattern, String>)> {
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
    #[serde(default)]
    pub value: Option<RegisterPattern>,

    /// Register value => Target name, on the register that selects the target. The first value
    /// that matches selects the target.
    #[serde(default, deserialize_with = "deserialize_variants")]
    pub variants: Option<IndexMap<RegisterPattern, String>>,
}

fn deserialize_variants<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<IndexMap<RegisterPattern, String>>, D::Error> {
    #[derive(Deserialize)]
    struct Unique(
        #[serde(deserialize_with = "maps_duplicate_key_is_error::deserialize")]
        IndexMap<RegisterPattern, String>,
    );

    Ok(Option::<Unique>::deserialize(deserializer)?.map(|unique| unique.0))
}

/// A register value, in which some bits may match any value.
///
/// In a target description, it is a number, or a string with a hex (`0x`) or binary (`0b`)
/// number in which `x` is a digit that matches any value, e.g. `"0x6184_xx01"`. `_` separates
/// digits. The bits above the digits must be 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegisterPattern {
    /// The bits that are compared.
    pub mask: u32,
    /// The value of the bits that are compared. It is 0 outside of `mask`.
    pub value: u32,
}

impl RegisterPattern {
    /// A pattern that matches only `value`.
    pub const fn exact(value: u32) -> Self {
        Self {
            mask: u32::MAX,
            value,
        }
    }

    /// Returns whether the register `value` matches the pattern.
    pub fn matches(&self, value: u32) -> bool {
        value & self.mask == self.value
    }
}

impl std::str::FromStr for RegisterPattern {
    type Err = String;

    fn from_str(pattern: &str) -> Result<Self, Self::Err> {
        let (digit_bits, digits) = if let Some(digits) = pattern.strip_prefix("0x") {
            (4, digits)
        } else if let Some(digits) = pattern.strip_prefix("0b") {
            (1, digits)
        } else {
            return Err(format!(
                "expected a value starting with 0x or 0b, found {pattern:?}"
            ));
        };

        let digit_mask = (1u64 << digit_bits) - 1;
        let (mut mask, mut value, mut bits) = (0u64, 0u64, 0);
        for digit in digits.chars().filter(|c| *c != '_') {
            let (digit_mask, digit) = match digit {
                'x' => (0, 0),
                _ => match digit.to_digit(1 << digit_bits) {
                    Some(digit) => (digit_mask, u64::from(digit)),
                    None => return Err(format!("invalid digit {digit:?} in {pattern:?}")),
                },
            };
            mask = mask << digit_bits | digit_mask;
            value = value << digit_bits | digit;
            bits += digit_bits;
            if bits > 32 {
                return Err(format!("{pattern:?} has more than 32 bits"));
            }
        }
        if bits == 0 {
            return Err(format!("{pattern:?} has no digits"));
        }

        Ok(Self {
            mask: (mask | u64::from(u32::MAX) << bits) as u32,
            value: value as u32,
        })
    }
}

impl std::fmt::Display for RegisterPattern {
    /// Writes the pattern in hex if each hex digit is either compared or not, or in binary
    /// otherwise.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.mask == u32::MAX {
            return write!(f, "{:#x}", self.value);
        }

        let (prefix, digit_bits) = if (0..8).all(|i| matches!(self.mask >> (i * 4) & 0xf, 0 | 0xf))
        {
            ("0x", 4)
        } else {
            ("0b", 1)
        };
        let digits = 32 / digit_bits;
        let digit_mask = (1 << digit_bits) - 1;

        f.write_str(prefix)?;
        for i in (0..digits).rev() {
            let shift = i * digit_bits;
            if self.mask >> shift & digit_mask == 0 {
                f.write_str("x")?;
            } else {
                write!(f, "{:x}", self.value >> shift & digit_mask)?;
            }
            if i != 0 && i % 4 == 0 {
                f.write_str("_")?;
            }
        }
        Ok(())
    }
}

impl Serialize for RegisterPattern {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            serializer.collect_str(self)
        } else {
            (self.mask, self.value).serialize(serializer)
        }
    }
}

impl<'de> Deserialize<'de> for RegisterPattern {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            return deserializer.deserialize_any(RegisterPatternVisitor);
        }

        let (mask, value) = <(u32, u32)>::deserialize(deserializer)?;
        if value & !mask != 0 {
            return Err(serde::de::Error::custom(format!(
                "value {value:#x} has bits outside of mask {mask:#x}"
            )));
        }
        Ok(Self { mask, value })
    }
}

struct RegisterPatternVisitor;

impl serde::de::Visitor<'_> for RegisterPatternVisitor {
    type Value = RegisterPattern;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a 32-bit value, or a hex or binary value with x digits")
    }

    fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<RegisterPattern, E> {
        u32::try_from(value)
            .map(RegisterPattern::exact)
            .map_err(|_| E::invalid_value(serde::de::Unexpected::Unsigned(value), &self))
    }

    fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<RegisterPattern, E> {
        u32::try_from(value)
            .map(RegisterPattern::exact)
            .map_err(|_| E::invalid_value(serde::de::Unexpected::Signed(value), &self))
    }

    fn visit_str<E: serde::de::Error>(self, pattern: &str) -> Result<RegisterPattern, E> {
        pattern.parse().map_err(E::custom)
    }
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
            0x41414142: ChipB
            \"0b0100_0001_0100_0001_0100_0001_0100_0x11\": ChipC
            \"0xx000_00xx\": ChipD";

    #[test]
    fn id_register_values() {
        let method: ChipDetectionMethod =
            yaml_serde::from_str(&format!("!IdRegister\n{FICR}")).unwrap();
        let method = method.as_id_register().unwrap();
        assert_eq!(method.rom_table_part, Some(0x6));

        let matches = method
            .matches()
            .map(|(register, value)| (register.address, *value))
            .collect::<Vec<_>>();
        assert_eq!(matches, [(0x10000100, RegisterPattern::exact(0x52805))]);

        let (register, targets) = method.selector().unwrap();
        assert_eq!(register.address, 0x10000104);
        assert_eq!(targets[&RegisterPattern::exact(0x41414142)], "ChipB");
    }

    #[test]
    fn register_patterns() {
        for (pattern, mask, value, written) in [
            ("0x52805", u32::MAX, 0x52805, "0x52805"),
            ("0x6184_xx01", 0xffff_00ff, 0x6184_0001, "0x6184_xx01"),
            ("0xx", 0xffff_fff0, 0, "0x0000_000x"),
            (
                "0b1x_01",
                0xffff_fffb,
                0b1001,
                "0b0000_0000_0000_0000_0000_0000_0000_1x01",
            ),
        ] {
            let parsed = pattern.parse::<RegisterPattern>().unwrap();
            assert_eq!((parsed.mask, parsed.value), (mask, value), "{pattern}");
            assert_eq!(parsed.to_string(), written);
        }

        let pattern = "0x6184_xx01".parse::<RegisterPattern>().unwrap();
        assert!(pattern.matches(0x6184_2301));
        assert!(!pattern.matches(0x6184_2302));
        assert!(!pattern.matches(0x7184_2301));
    }

    #[test]
    fn register_patterns_reject_invalid_values() {
        for pattern in ["52805", "0x", "0x_", "0x12g4", "0b102", "0x1_0000_0000"] {
            assert!(pattern.parse::<RegisterPattern>().is_err(), "{pattern}");
        }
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
            (
                "{ address: 0x0, variants: { 0x1: A, '0x0000_0001': B } }",
                "duplicate",
            ),
            ("{ address: 0x0, variants: { '0x1y': A } }", "invalid digit"),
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
