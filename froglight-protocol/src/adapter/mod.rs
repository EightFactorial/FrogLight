//! TODO
#![allow(clippy::wildcard_imports, reason = "Super")]
#![allow(unused_imports, reason = "Used depending on features")]

#[cfg(feature = "nbt")]
mod froglight_nbt;
#[cfg(feature = "nbt")]
pub use froglight_nbt::{nbt, nbt_borrowed};

#[cfg(feature = "snbt")]
mod froglight_snbt;
#[cfg(feature = "snbt")]
pub use froglight_snbt::{snbt, snbt_borrowed};

#[cfg(feature = "json")]
mod serde_json;
#[cfg(feature = "json")]
pub use serde_json::{json, json_borrowed};
