//! Block shapes for all [`Version`](froglight_common::version::Version)s.
//!
//! @generated
#![allow(clippy::unreadable_literal, clippy::wildcard_imports, reason = "Generated code")]

use froglight_block::block::*;

generate! {
    @shape
    SHAPE_0 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 0f64, 0f64, 0f64)]) }
    SHAPE_1 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 1f64, 1f64, 1f64)]) }
    SHAPE_2 => { BlockShape::new(&[BlockAabb::new_xyz(0.125f64, 0f64, 0.125f64, 0.875f64, 0.75f64, 0.875f64)]) }
    SHAPE_3 => { BlockShape::FULL }
    SHAPE_4 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 1f64, 0.5f64, 1f64)]) }
    SHAPE_5 => { BlockShape::new(&[BlockAabb::new_xyz(0.125f64, 0f64, 0.125f64, 0.875f64, 0.8125f64, 0.875f64)]) }
    SHAPE_6 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 1f64, 0.8125f64, 1f64)]) }
    SHAPE_7 => { BlockShape::new(&[BlockAabb::new_xyz(0.125f64, 0f64, 0.125f64, 0.875f64, 0.625f64, 0.875f64)]) }
    SHAPE_8 => { BlockShape::new(&[BlockAabb::new_xyz(0.0625f64, 0f64, 0.0625f64, 0.9375f64, 1f64, 0.9375f64)]) }
    SHAPE_9 => { BlockShape::new(&[BlockAabb::new_xyz(0.125f64, 0f64, 0.125f64, 0.875f64, 1f64, 0.875f64)]) }
    SHAPE_10 => { BlockShape::new(&[BlockAabb::new_xyz(0.3125f64, 0f64, 0.3125f64, 0.6875f64, 0.625f64, 0.6875f64)]) }
    SHAPE_11 => { BlockShape::new(&[BlockAabb::new_xyz(0.3125f64, 0f64, 0.3125f64, 0.6875f64, 0.375f64, 0.6875f64)]) }
    SHAPE_12 => { BlockShape::new(&[BlockAabb::new_xyz(0.375f64, 0f64, 0.375f64, 0.625f64, 0.625f64, 0.625f64)]) }
    SHAPE_13 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 1f64, 0.0625f64, 1f64)]) }
    SHAPE_14 => { BlockShape::new(&[BlockAabb::new_xyz(0.0625f64, 0f64, 0.0625f64, 0.9375f64, 0.875f64, 0.9375f64)]) }
    SHAPE_15 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 1f64, 0.9375f64, 1f64)]) }
    SHAPE_16 => { BlockShape::new(&[BlockAabb::new_xyz(0.25f64, 0f64, 0.25f64, 0.75f64, 1f64, 0.75f64)]) }
    SHAPE_17 => { BlockShape::new(&[BlockAabb::new_xyz(0.1875f64, 0f64, 0.1875f64, 0.8125f64, 1f64, 0.8125f64)]) }
    SHAPE_18 => { BlockShape::new(&[BlockAabb::new_xyz(0.0625f64, 0f64, 0.0625f64, 0.9375f64, 0.03125f64, 0.9375f64)]) }
    SHAPE_19 => { BlockShape::new(&[BlockAabb::new_xyz(0.0625f64, 0f64, 0.0625f64, 0.9375f64, 0.75f64, 0.9375f64)]) }
    SHAPE_20 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 1f64, 0.125f64, 1f64)]) }
    SHAPE_21 => { BlockShape::new(&[BlockAabb::new_xyz(0.0625f64, 0f64, 0.0625f64, 0.9375f64, 0.09375f64, 0.9375f64)]) }
    SHAPE_22 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0.5f64, 0f64, 1f64, 1f64, 1f64)]) }
    SHAPE_23 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 1f64, 0.75f64, 1f64)]) }
    SHAPE_24 => { BlockShape::new(&[BlockAabb::new_xyz(0.4375f64, 0.125f64, 0.4375f64, 0.5625f64, 0.875f64, 0.5625f64)]) }
    SHAPE_25 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0.375f64, 0f64, 1f64, 0.75f64, 1f64)]) }
    SHAPE_26 => { BlockShape::new(&[BlockAabb::new_xyz(0.25f64, 0.8125f64, 0.25f64, 0.75f64, 1f64, 0.75f64)]) }
    SHAPE_27 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0.0625f64, 0f64, 1f64, 0.15625f64, 1f64)]) }
    SHAPE_28 => { BlockShape::new(&[BlockAabb::new_xyz(0.1875f64, 0f64, 0.1875f64, 0.8125f64, 0.5f64, 0.8125f64)]) }
    SHAPE_29 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 1f64, 0.375f64, 1f64)]) }
    SHAPE_30 => { BlockShape::new(&[BlockAabb::new_xyz(0.3125f64, 0.3125f64, 0.3125f64, 0.6875f64, 0.6875f64, 0.6875f64)]) }
    SHAPE_31 => { BlockShape::FULL }
    SHAPE_32 => { BlockShape::new(&[BlockAabb::new_xyz(0.1875f64, 0f64, 0.1875f64, 0.75f64, 0.4375f64, 0.75f64)]) }
    SHAPE_33 => { BlockShape::new(&[BlockAabb::new_xyz(0.0625f64, 0f64, 0.125f64, 0.9375f64, 1f64, 0.875f64)]) }
    SHAPE_34 => { BlockShape::new(&[BlockAabb::new_xyz(0.1875f64, 0f64, 0.1875f64, 0.8125f64, 0.625f64, 0.8125f64)]) }
    SHAPE_35 => { BlockShape::new(&[BlockAabb::new_xyz(0.125f64, 0f64, 0.125f64, 0.875f64, 0.9375f64, 0.875f64)]) }
    SHAPE_36 => { BlockShape::new(&[BlockAabb::new_xyz(0.125f64, 0f64, 0.125f64, 0.875f64, 0.25f64, 0.875f64)]) }
    SHAPE_37 => { BlockShape::new(&[BlockAabb::new_xyz(0.375f64, 0f64, 0.375f64, 0.625f64, 0.375f64, 0.625f64)]) }
    SHAPE_38 => { BlockShape::new(&[BlockAabb::new_xyz(0.25f64, 0f64, 0.25f64, 0.75f64, 0.75f64, 0.75f64)]) }
    SHAPE_39 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 1f64, 0.125f64, 0.125f64)]) }
    SHAPE_40 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 1f64, 0.5625f64, 1f64)]) }
    SHAPE_41 => { BlockShape::new(&[BlockAabb::new_xyz(0.375f64, 0.4375f64, 0.375f64, 0.625f64, 0.5625f64, 0.625f64)]) }
    SHAPE_42 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 1f64, 0.4375f64, 1f64)]) }
    SHAPE_43 => { BlockShape::new(&[BlockAabb::new_xyz(0.25f64, 0f64, 0.25f64, 0.75f64, 0.5625f64, 0.75f64)]) }
    SHAPE_44 => { BlockShape::new(&[BlockAabb::new_xyz(0.125f64, 0f64, 0.125f64, 0.875f64, 0.1875f64, 0.875f64)]) }
    SHAPE_45 => { BlockShape::new(&[BlockAabb::new_xyz(0.4375f64, 0.5f64, 0.4375f64, 0.5625f64, 0.875f64, 0.5625f64)]) }
    SHAPE_46 => { BlockShape::new(&[BlockAabb::new_xyz(0.1875f64, 0f64, 0.1875f64, 0.8125f64, 0.875f64, 0.8125f64)]) }
    SHAPE_47 => { BlockShape::new(&[BlockAabb::new_xyz(0.3125f64, 0f64, 0.3125f64, 0.6875f64, 1f64, 0.6875f64)]) }
    SHAPE_48 => { BlockShape::new(&[BlockAabb::new_xyz(0.125f64, 0.8125f64, 0.125f64, 0.875f64, 1f64, 0.875f64)]) }
    SHAPE_49 => { BlockShape::new(&[BlockAabb::new_xyz(0.125f64, 0.625f64, 0.125f64, 0.875f64, 1f64, 0.875f64)]) }
    SHAPE_50 => { BlockShape::new(&[BlockAabb::new_xyz(0f64, 0f64, 0f64, 1f64, 0.09375f64, 1f64)]) }
    SHAPE_51 => { BlockShape::new(&[BlockAabb::new_xyz(0.25f64, 0f64, 0.25f64, 0.75f64, 0.5f64, 0.75f64)]) }
    SHAPE_52 => { BlockShape::new(&[BlockAabb::new_xyz(0.0625f64, 0.125f64, 0.0625f64, 0.9375f64, 1f64, 0.9375f64)]) }
}
