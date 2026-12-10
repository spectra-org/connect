//! The keys only Spectra reads: its menu and its bar entry (175).

use serde::{Deserialize, Serialize};

/// `[menu]`: the bar entry's popout.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Menu {
    /// Paired devices out of reach: `show` (dimmed, at the end) or `hide`.
    /// The window always lists them.
    pub away: Away,
    /// Device rows at most; past it the last row is "n more in Connect".
    #[schemars(range(min = 1, max = 20))]
    pub max_rows: u32,
}

impl Default for Menu {
    fn default() -> Self {
        Self {
            away: Away::Show,
            max_rows: 6,
        }
    }
}

#[derive(
    Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, Default, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Away {
    #[default]
    Show,
    Hide,
}

/// `[bar]`: the one connect entry.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Bar {
    /// `devices`: a devices glyph with the count in reach under it (CE2);
    /// `main`: the first device's glyph with a count badge (CE1).
    pub look: BarLook,
}

#[derive(
    Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, Default, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum BarLook {
    #[default]
    Devices,
    Main,
}
