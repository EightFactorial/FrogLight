//! TODO

use froglight_platform::prelude::*;
use froglight_registry::storage::RegistryStorage;

use crate::generated::v26_1::V26_1;

impl froglight_registry::version::RegistryVersion for V26_1 {
    const REGISTRY: &'static LazyLock<RwLock<RegistryStorage>> = {
        static STATIC: LazyLock<RwLock<RegistryStorage>> =
            LazyLock::new(|| RwLock::new(V26_1::new_registry()));
        &STATIC
    };

    fn new_registry() -> RegistryStorage {
        RegistryStorage::build::<Self>(alloc::vec![], alloc::vec![])
    }
}
