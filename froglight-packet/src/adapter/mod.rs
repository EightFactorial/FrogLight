//! TODO
#![allow(clippy::wildcard_imports, reason = "Super")]
#![allow(unused_imports, reason = "Used depending on features")]

mod froglight_nbt;
pub use froglight_nbt::{nbt, nbt_borrowed};

mod froglight_snbt;
pub use froglight_snbt::{snbt, snbt_borrowed};

mod serde_json;
pub use serde_json::{json, json_borrowed};
