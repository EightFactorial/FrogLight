//! TODO
#![expect(clippy::excessive_precision, reason = "Ignored")]
#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

use froglight_protocol::{varint::VarIntType, *};
use serde::{Deserialize, Serialize};

macro_rules! test_numeric {
    ($ty:ty: $($value:literal),*) => {
        $(
            let mut buf = [0u8; core::mem::size_of::<$ty>()];
            to_writer(buf.as_mut_slice(), &$value).unwrap();
            assert_eq!(buf, $value.to_be_bytes());

            let out: $ty = from_slice(buf.as_slice()).unwrap();
            assert_eq!(out, $value);
        )*
    };
    (var $ty:ty: $($value:literal $bytes:pat),*) => {
        $(
            let mut buf = [0u8; <$ty as VarIntType>::MAX_BYTES];
            to_writer(buf.as_mut_slice(), &Var($value)).unwrap();
            core::assert_matches!(buf, $bytes);

            let out: Var<$ty> = from_slice(buf.as_slice()).unwrap();
            assert_eq!(out, Var($value));
        )*
    };
}

#[cfg(all(feature = "std", feature = "tracing"))]
fn trace() -> tracing::subscriber::DefaultGuard {
    use tracing_subscriber::{fmt, prelude::*};
    let subscriber = tracing_subscriber::registry().with(fmt::layer().with_test_writer());

    tracing::subscriber::set_default(subscriber)
}

#[test]
#[rust_analyzer::skip]
fn numeric() {
    #[cfg(all(feature = "std", feature = "tracing"))]
    let _guard = trace();

    test_numeric!(u8: 0u8, 1u8, 254u8, 255u8);
    test_numeric!(u16: 0u16, 1u16, 65_534u16, 65_535u16);
    test_numeric!(u32: 0u32, 1u32, 4_294_967_294_u32, 4_294_967_295_u32);
    test_numeric!(u64: 0u64, 1u64, 18_446_744_073_709_551_614_u64, 18_446_744_073_709_551_615_u64);
    test_numeric!(u128:
        0u128,
        1u128,
        340_282_366_920_938_463_463_374_607_431_768_211_454_u128,
        340_282_366_920_938_463_463_374_607_431_768_211_455_u128
    );

    test_numeric!(var u8: 0u8 [0, 0], 1u8 [1, 0], 127u8 [127, 0], 128u8 [128, 1], 255u8 [255, 1]);
    test_numeric!(var u16: 0u16 [0, 0, 0], 1u16 [1, 0, 0], 32_767u16 [255, 255, 1], 32_768u16 [128, 128, 2], 65_535u16 [255, 255, 3]);
    test_numeric!(var u32:
        0u32 [0, 0, ..],
        1u32 [1, 0, ..],
        2_147_483_647_u32 [255, 255, 255, 255, 7],
        2_147_483_648_u32 [128, 128, 128, 128, 8],
        4_294_967_295_u32 [255, 255, 255, 255, 15]
    );
    test_numeric!(var u64:
        0u64 [0, 0, ..],
        1u64 [1, 0, ..],
        9_223_372_036_854_775_807_u64 [255, 255, 255, 255, 255, 255, 255, 255, 127, ..],
        9_223_372_036_854_775_808_u64 [128, 128, 128, 128, 128, 128, 128, 128, 128, 1, ..],
        18_446_744_073_709_551_615_u64 [255, 255, 255, 255, 255, 255, 255, 255, 255, 1, ..]
    );
    test_numeric!(var u128:
        0u128 [0, 0, ..],
        1u128 [1, 0, ..],
        170_141_183_460_469_231_731_687_303_715_884_105_727_u128 [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 1],
        170_141_183_460_469_231_731_687_303_715_884_105_728_u128 [128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 2],
        340_282_366_920_938_463_463_374_607_431_768_211_455_u128 [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 3]
    );

    // ---

    test_numeric!(i8: 0i8, 1i8, -127i8, 127i8);
    test_numeric!(i16: 0i16, 1i16, -32_767i16, 32_767i16);
    test_numeric!(i32: 0i32, 1i32, -2_147_483_647_i32, 2_147_483_647_i32);
    test_numeric!(i64: 0i64, 1i64, -9_223_372_036_854_775_807_i64, 9_223_372_036_854_775_807_i64);
    test_numeric!(i128:
        0i128,
        1i128,
        -170_141_183_460_469_231_731_687_303_715_884_105_727_i128,
        170_141_183_460_469_231_731_687_303_715_884_105_727_i128
    );

    test_numeric!(var i8: 0i8 [0, 0], 1i8 [1, 0], -1i8 [255, 1], 127i8 [127, 0], -128i8 [128, 1]);
    test_numeric!(var i16: 0i16 [0, 0, 0], 1i16 [1, 0, 0], -1i16 [255, 255, 3], 32_767i16 [255, 255, 1], -32_768i16 [128, 128, 2]);
    test_numeric!(var i32:
        0i32 [0, 0, ..],
        1i32 [1, 0, ..],
        -1i32 [255, 255, 255, 255, 15],
        2_147_483_647_i32 [255, 255, 255, 255, 7],
        -2_147_483_648_i32 [128, 128, 128, 128, 8]
    );
    test_numeric!(var i64:
        0i64 [0, 0, ..],
        1i64 [1, 0, ..],
        -1i64 [255, 255, 255, 255, 255, 255, 255, 255, 255, 1, ..],
        9_223_372_036_854_775_807_i64 [255, 255, 255, 255, 255, 255, 255, 255, 127, ..],
        -9_223_372_036_854_775_808_i64 [128, 128, 128, 128, 128, 128, 128, 128, 128, 1, ..]
    );
    test_numeric!(var i128:
        0i128 [0, 0, ..],
        1i128 [1, 0, ..],
        -1i128 [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 3],
        170_141_183_460_469_231_731_687_303_715_884_105_727_i128 [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 1],
        -170_141_183_460_469_231_731_687_303_715_884_105_728_i128 [128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 2]
    );

    // ---

    test_numeric!(f32: 0f32, 1f32, 3.402_823_466_385_288_6e38_f32, 1.175_494_350_822_287_5e-38_f32);
    test_numeric!(f64: 0f64, 1f64, 1.797_693_134_862_315_7e308_f64, 2.225_073_858_507_201_4e-308_f64);
}

#[test]
fn optional() {
    #[cfg(all(feature = "std", feature = "tracing"))]
    let _guard = trace();

    let mut buf = [0u8; 1];
    to_writer(buf.as_mut_slice(), &None::<u8>).unwrap();
    assert_eq!(buf, [0]);

    let mut buf = [0u8; 2];
    to_writer(buf.as_mut_slice(), &Some(42u8)).unwrap();
    assert_eq!(buf, [1, 42]);

    let mut buf = [0u8; 5];
    to_writer(buf.as_mut_slice(), &Some(42u32)).unwrap();
    assert_eq!(buf, [1, 0, 0, 0, 42]);
}

#[test]
fn structs() {
    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Test {
        a: u8,
        b: u16,
        c: u32,
        d: u64,
        e: u128,
    }

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct NestedTest {
        outer: u8,
        inner: Test,
    }

    #[cfg(all(feature = "std", feature = "tracing"))]
    let _guard = trace();

    let test = Test { a: 1, b: 2, c: 3, d: 4, e: 5 };

    let mut buf = [0u8; 1 + 2 + 4 + 8 + 16];
    to_writer(buf.as_mut_slice(), &test).unwrap();
    assert_eq!(
        buf,
        [
            1, // a
            0, 2, // b
            0, 0, 0, 3, // c
            0, 0, 0, 0, 0, 0, 0, 4, // d
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5 // e
        ]
    );

    let out = from_slice::<Test>(&buf).unwrap();
    assert_eq!(out, test);

    // ---

    let test = NestedTest { outer: 42, inner: Test { a: 1, b: 2, c: 3, d: 4, e: 5 } };

    let mut buf = [0u8; 1 + 1 + 2 + 4 + 8 + 16];
    to_writer(buf.as_mut_slice(), &test).unwrap();
    assert_eq!(
        buf,
        [
            42, // outer
            1,  // inner.a
            0, 2, // inner.b
            0, 0, 0, 3, // inner.c
            0, 0, 0, 0, 0, 0, 0, 4, // inner.d
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5 // inner.e
        ]
    );

    let out = from_slice::<NestedTest>(&buf).unwrap();
    assert_eq!(out, test);
}

#[test]
fn enums() {
    #[repr(u8)]
    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    enum Test {
        A = 10,
        B(u8) = 11,
        C { x: u16, y: u32 } = 12,
        D(&'static str) = 13,
    }

    #[cfg(all(feature = "std", feature = "tracing"))]
    let _guard = trace();

    let mut buf = [0u8; 1];
    to_writer(buf.as_mut_slice(), &Test::A).unwrap();
    assert_eq!(buf, [0]);

    let out = from_slice::<Test>(&[0]).unwrap();
    assert_eq!(out, Test::A);

    // ---

    let mut buf = [0u8; 1 + 1];
    to_writer(buf.as_mut_slice(), &Test::B(42)).unwrap();
    assert_eq!(buf, [1, 42]);

    let out = from_slice::<Test>(&[1, 42]).unwrap();
    assert_eq!(out, Test::B(42));

    // ---

    let mut buf = [0u8; 1 + 2 + 4];
    to_writer(buf.as_mut_slice(), &Test::C { x: 2, y: 3 }).unwrap();
    assert_eq!(buf, [2, 0, 2, 0, 0, 0, 3]);

    let out = from_slice::<Test>(&[2, 0, 2, 0, 0, 0, 3]).unwrap();
    assert_eq!(out, Test::C { x: 2, y: 3 });

    // ---

    let mut buf = [0u8; 1 + 1 + 4];
    to_writer(buf.as_mut_slice(), &Test::D("test")).unwrap();
    assert_eq!(buf, [3, 4, 116, 101, 115, 116]);

    let out = from_slice::<Test>(&[3, 4, 116, 101, 115, 116]).unwrap();
    assert_eq!(out, Test::D("test"));
}

#[test]
#[cfg(feature = "alloc")]
fn lists() {
    use alloc::{vec, vec::Vec};

    #[cfg(all(feature = "std", feature = "tracing"))]
    let _guard = trace();

    let vec = vec![1u8, 2u8, 3u8, 255u8];

    let mut buf = [0u8; 1 + 1 + 1 + 1 + 1];
    to_writer(buf.as_mut_slice(), &vec).unwrap();
    assert_eq!(buf, [4, 1, 2, 3, 255]);

    let out = from_slice::<Vec<u8>>(&buf).unwrap();
    assert_eq!(out, vec);

    // ---

    let vec = vec![1u32, 2u32, 3u32, 255u32];

    let mut buf = [0u8; 1 + 4 + 4 + 4 + 4];
    to_writer(buf.as_mut_slice(), &vec).unwrap();
    assert_eq!(buf, [4, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 255]);

    let out = from_slice::<Vec<u32>>(&buf).unwrap();
    assert_eq!(out, vec);

    // ---

    let vec = vec![Var(-1i128), Var(0i128), Var(1i128), Var(127i128), Var(-128i128), Var(0i128)];

    let mut buf = Vec::new();
    to_writer(&mut buf, &vec).unwrap();
    assert_eq!(
        buf,
        [
            6, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
            255, 3, 0, 1, 127, 128, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
            255, 255, 255, 255, 255, 3, 0
        ]
    );

    let out = from_slice::<Vec<Var<i128>>>(&buf).unwrap();
    assert_eq!(out, vec);
}

#[test]
#[cfg(feature = "alloc")]
fn maps() {
    use alloc::collections::{BTreeMap, BTreeSet};

    #[cfg(all(feature = "std", feature = "tracing"))]
    let _guard = trace();

    let mut map = BTreeMap::<u8, &'static str>::new();
    map.insert(1, "a");
    map.insert(2, "bc");
    map.insert(100, "defg");

    let mut buf = [0u8; 1 + (1 + 2) + (1 + 3) + (1 + 5)];
    to_writer(buf.as_mut_slice(), &map).unwrap();
    assert_eq!(buf, [3, 1, 1, b'a', 2, 2, b'b', b'c', 100, 4, b'd', b'e', b'f', b'g']);

    let out = from_slice::<BTreeMap<u8, &'static str>>(&[
        3, 1, 1, b'a', 2, 2, b'b', b'c', 100, 4, b'd', b'e', b'f', b'g',
    ])
    .unwrap();
    assert_eq!(out, map);

    // ---

    let mut set = BTreeSet::<u8>::new();
    set.insert(1);
    set.insert(2);
    set.insert(100);

    let mut buf = [0u8; 1 + (1) + (1) + (1)];
    to_writer(buf.as_mut_slice(), &set).unwrap();
    assert_eq!(buf, [3, 1, 2, 100]);

    let out = from_slice::<BTreeSet<u8>>(&[3, 1, 2, 100]).unwrap();
    assert_eq!(out, set);
}
