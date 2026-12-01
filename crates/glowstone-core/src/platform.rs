use serde::{Deserialize, Serialize};

/// Game runtimes supported by GlowstoneCL.
///
/// Java and Horizon deliberately have separate mod execution models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GamePlatform {
    Java,
    Horizon,
    /// Unofficial offline fork of Horizon; uses the player's existing Minecraft files.
    HorizonOffline,
}

impl GamePlatform {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Java => "Minecraft Java",
            Self::Horizon => "Horizon",
            Self::HorizonOffline => "Horizon Offline",
        }
    }
}

/// Java client distribution installed on top of the selected Minecraft version.
///
/// This is deliberately separate from [LoaderKind]: Glowstone Java can use its
/// own client layer while Fabric/Forge/NeoForge/Quilt remain optional mod loaders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientDistribution {
    Vanilla,
    Glowstone,
}

impl Default for ClientDistribution {
    fn default() -> Self {
        Self::Vanilla
    }
}

impl ClientDistribution {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Vanilla => "Minecraft Vanilla",
            Self::Glowstone => "Glowstone Java",
        }
    }

    pub const fn is_valid_for(self, platform: GamePlatform) -> bool {
        !matches!(self, Self::Glowstone) || matches!(platform, GamePlatform::Java)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoaderKind {
    Vanilla,
    Forge,
    NeoForge,
    Fabric,
    Quilt,
    HorizonContent,
    HorizonNative,
}

impl LoaderKind {
    pub const fn is_valid_for(self, platform: GamePlatform) -> bool {
        matches!(
            (platform, self),
            (
                GamePlatform::Java,
                Self::Vanilla | Self::Forge | Self::NeoForge | Self::Fabric | Self::Quilt
            ) | (
                GamePlatform::Horizon | GamePlatform::HorizonOffline,
                Self::HorizonContent | Self::HorizonNative
            )
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_and_horizon_loaders_are_separate() {
        assert!(LoaderKind::Fabric.is_valid_for(GamePlatform::Java));
        assert!(!LoaderKind::Fabric.is_valid_for(GamePlatform::Horizon));
        assert!(LoaderKind::HorizonNative.is_valid_for(GamePlatform::Horizon));
        assert!(!LoaderKind::HorizonNative.is_valid_for(GamePlatform::Java));
    }
}
