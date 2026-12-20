//! TODO

use froglight_platform::prelude::*;
use froglight_registry::storage::RegistryStorage;

use crate::generated::v26_2::V26_2;

impl froglight_registry::version::RegistryVersion for V26_2 {
    const REGISTRY: &'static LazyLock<RwLock<RegistryStorage>> = {
        static STATIC: LazyLock<RwLock<RegistryStorage>> =
            LazyLock::new(|| RwLock::new(V26_2::new_registry()));
        &STATIC
    };

    fn new_registry() -> RegistryStorage {
        RegistryStorage::build::<Self>(alloc::vec![], alloc::vec![])
    }
}
