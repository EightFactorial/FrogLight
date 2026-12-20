//! TODO

#[cfg(feature = "item-data")]
mod component;
#[cfg(feature = "item-data")]
pub use component::{ComponentData, ComponentType};

mod item;
pub use item::{Item, ItemType};

mod metadata;
pub use metadata::ItemMetadata;
