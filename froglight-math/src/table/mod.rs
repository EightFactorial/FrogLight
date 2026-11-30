//! Precalculated tables and estimations.
#![allow(clippy::disallowed_methods, reason = "Precomputed tables")]

cfg_select! {
    feature = "std" => {
        use std::sync::LazyLock;
    }
    feature = "once_cell" => {
        use once_cell::sync::Lazy as LazyLock;
    }
    _ => {
        compile_error!("Either the `std` or `once_cell` feature must be enabled!");
    }
}

mod atan;
pub use atan::*;

mod sincos;
pub use sincos::*;
