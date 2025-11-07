#[cfg(feature = "cli")]
use clap::ValueEnum;

use libkeyfinder_sys::KeyFinderKey;

/// Macro to generate key notation mapping functions.
///
/// This eliminates repetition across the three notation systems by generating
/// the match statements from a simple mapping table.
macro_rules! key_map {
    ($fn_name:ident, $($key:ident => $notation:expr),* $(,)?) => {
        fn $fn_name(key: KeyFinderKey) -> &'static str {
            match key {
                $(KeyFinderKey::$key => $notation,)*
                KeyFinderKey::Silence => "",
            }
        }
    };
}

/// Musical key notation systems.
///
/// Different DJ software and music theory traditions use different notations
/// for representing musical keys.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "cli", derive(ValueEnum))]
pub enum KeyNotation {
    /// Standard notation (e.g., "A", "Am", "Bb")
    Standard,
    /// Camelot Wheel notation (e.g., "8A", "11B")
    /// See: http://mixedinkey.com/HowTo
    Camelot,
    /// Open Key notation (e.g., "1m", "4d")
    /// See: https://beatunes.com/en/open-key-notation.html
    #[cfg_attr(feature = "cli", value(name = "openkey"))]
    OpenKey,
}

impl KeyNotation {

    /// Format a detected key using this notation system.
    pub fn format(&self, key: KeyFinderKey) -> &'static str {
        match self {
            KeyNotation::Standard => Self::format_standard(key),
            KeyNotation::Camelot => Self::format_camelot(key),
            KeyNotation::OpenKey => Self::format_openkey(key),
        }
    }

    // Standard Key Notation
    key_map!(format_standard,
        AMajor     => "A",    AMinor     => "Am",
        BFlatMajor => "Bb",   BFlatMinor => "Bbm",
        BMajor     => "B",    BMinor     => "Bm",
        CMajor     => "C",    CMinor     => "Cm",
        DFlatMajor => "Db",   DFlatMinor => "Dbm",
        DMajor     => "D",    DMinor     => "Dm",
        EFlatMajor => "Eb",   EFlatMinor => "Ebm",
        EMajor     => "E",    EMinor     => "Em",
        FMajor     => "F",    FMinor     => "Fm",
        GFlatMajor => "Gb",   GFlatMinor => "Gbm",
        GMajor     => "G",    GMinor     => "Gm",
        AFlatMajor => "Ab",   AFlatMinor => "Abm",
    );

    // Camelot Key Notation
    key_map!(format_camelot,
        AMajor     => "11B",  AMinor     => "8A",
        BFlatMajor => "6B",   BFlatMinor => "3A",
        BMajor     => "1B",   BMinor     => "10A",
        CMajor     => "8B",   CMinor     => "5A",
        DFlatMajor => "3B",   DFlatMinor => "12A",
        DMajor     => "10B",  DMinor     => "7A",
        EFlatMajor => "5B",   EFlatMinor => "2A",
        EMajor     => "12B",  EMinor     => "9A",
        FMajor     => "7B",   FMinor     => "4A",
        GFlatMajor => "2B",   GFlatMinor => "11A",
        GMajor     => "9B",   GMinor     => "6A",
        AFlatMajor => "4B",   AFlatMinor => "1A",
    );

    // Open Key Notation
    key_map!(format_openkey,
        AMajor     => "4d",   AMinor     => "1m",
        BFlatMajor => "11d",  BFlatMinor => "8m",
        BMajor     => "6d",   BMinor     => "3m",
        CMajor     => "1d",   CMinor     => "10m",
        DFlatMajor => "8d",   DFlatMinor => "5m",
        DMajor     => "3d",   DMinor     => "12m",
        EFlatMajor => "10d",  EFlatMinor => "7m",
        EMajor     => "5d",   EMinor     => "2m",
        FMajor     => "12d",  FMinor     => "9m",
        GFlatMajor => "7d",   GFlatMinor => "4m",
        GMajor     => "2d",   GMinor     => "11m",
        AFlatMajor => "9d",   AFlatMinor => "6m",
    );
}
