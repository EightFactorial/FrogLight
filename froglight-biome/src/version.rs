//! TODO

use froglight_common::version::Version;
pub use froglight_platform::types::*;
pub use froglight_registry_template::version_implement;

use crate::storage::BiomeStorage;

/// A [`BiomeStorage`] for a [`Version`].
pub trait BiomeVersion: Version {
    /// The [`BiomeStorage`] for this [`Version`].
    const BIOMES: &'static ::froglight_platform::types::OnceLock<BiomeStorage>;

    /// Get the [`BiomeStorage`] for this [`Version`].
    #[inline]
    #[must_use]
    fn biomes() -> &'static BiomeStorage {
        <Self as BiomeVersion>::BIOMES.get_or_init(<Self as BiomeVersion>::new_biomes)
    }

    /// Create a new [`BiomeStorage`] for this [`Version`].
    /// # Warning
    /// This will create a new [`BiomeStorage`] each time it is called!
    ///
    /// Unless you are modifying the global, you should probably be using
    /// [`BiomeVersion::biomes`]!
    #[must_use]
    fn new_biomes() -> BiomeStorage;
}
