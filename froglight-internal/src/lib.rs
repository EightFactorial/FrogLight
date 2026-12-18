#![doc = include_str!("../README.md")]
#![no_std]

pub mod modules {
    //! Re-exports of all of froglight's modules.

    #[cfg(feature = "network")]
    pub use froglight_api as api;
    pub use froglight_biome as biome;
    pub use froglight_block as block;
    #[cfg(feature = "bevy")]
    pub use froglight_brigadier as brigadier;
    pub use froglight_common as common;
    pub use froglight_entity as entity;
    #[cfg(feature = "facet")]
    pub use froglight_facet as facet;
    #[cfg(feature = "bevy")]
    pub use froglight_instance as instance;
    pub use froglight_inventory as inventory;
    pub use froglight_math as math;
    pub use froglight_mutf8 as mutf8;
    pub use froglight_nbt as nbt;
    #[cfg(feature = "network")]
    pub use froglight_network as network;
    pub use froglight_packet as packet;
    pub use froglight_physics as physics;
    pub use froglight_player as player;
    pub use froglight_protocol as proto;
    pub use froglight_registry as registry;
    pub use froglight_snbt as snbt;
    pub use froglight_text as text;
    #[cfg(feature = "bevy")]
    pub use froglight_tick as tick;
    pub use froglight_world as world;
}

#[cfg(feature = "bevy")]
pub mod bevy;

pub mod prelude {
    //! Re-exports of common types, traits, and macros.

    #[cfg(feature = "facet")]
    pub use crate::modules::facet::prelude::*;
    #[cfg(feature = "network")]
    pub use crate::modules::{api::prelude::*, network::prelude::*};
    pub use crate::modules::{
        biome::prelude::*, block::prelude::*, common::prelude::*, entity::prelude::*,
        inventory::prelude::*, math::prelude::*, mutf8::prelude::*, nbt::prelude::*,
        packet::prelude::*, physics::prelude::*, player::prelude::*, proto::Var,
        registry::prelude::*, snbt::prelude::*, text::prelude::*, world::prelude::*,
    };
    #[cfg(feature = "bevy")]
    pub use crate::{
        bevy::plugins::FroglightPlugins,
        modules::{brigadier::prelude::*, instance::prelude::*, tick::prelude::*},
    };
}
