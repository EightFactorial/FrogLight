//! TODO

use froglight_platform::types::*;
use froglight_protocol::varint::*;
use serde::{Deserialize, Serialize};

macro_rules! test {
    ($($val:tt)*) => {{
        let value = Wrapper([$($val)*].into_iter().collect());
        let json = serde_json::to_string(&value).unwrap();
        let bytes = froglight_protocol::to_vec(&value).unwrap();

        println!();

        let json_out = serde_json::from_str::<Wrapper>(&json);
        let bytes_out = froglight_protocol::from_slice::<Wrapper>(&bytes);

        println!();
        println!("In:");
        println!("  Value: {value:?}");
        println!("   JSON: {json}");
        println!("  Bytes: {bytes:?}");
        println!("---");

        let json_out = json_out.unwrap();
        let bytes_out = bytes_out.unwrap();

        println!("Out:");
        println!("  Value: {value:?}");
        println!("   JSON: {json_out:?}");
        println!("  Bytes: {bytes_out:?}");
        println!();

        assert_eq!(value, json_out);
        assert_eq!(value, bytes_out);
    }}
}

#[cfg(all(feature = "std", feature = "tracing"))]
fn trace() -> tracing::subscriber::DefaultGuard {
    use tracing_subscriber::{fmt, prelude::*};
    let subscriber = tracing_subscriber::registry().with(fmt::layer().with_test_writer());

    tracing::subscriber::set_default(subscriber)
}

#[test]
fn indexmap() {
    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Wrapper(IndexMap<Var<u32>, MapValue>);

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct MapValue {
        a: Option<Var<u32>>,
        b: ValueEnum,
    }

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    enum ValueEnum {
        A,
        B(Var<u32>),
        C(u32),
    }

    #[cfg(all(feature = "std", feature = "tracing"))]
    let _guard = trace();

    test![(Var(0), MapValue { a: None, b: ValueEnum::A })];
    test![(Var(10), MapValue { a: Some(Var(11)), b: ValueEnum::A })];

    test![(Var(20), MapValue { a: None, b: ValueEnum::B(Var(21)) })];
    test![(Var(22), MapValue { a: Some(Var(23)), b: ValueEnum::B(Var(24)) })];

    test![(Var(30), MapValue { a: None, b: ValueEnum::C(31) })];
    test![(Var(32), MapValue { a: Some(Var(33)), b: ValueEnum::C(34) })];
}

#[test]
fn uuid() {
    use uuid::Uuid;

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Wrapper(Vec<UuidAdapter>);

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct UuidAdapter {
        #[serde(with = "uuid::serde::compact")]
        uuid: Uuid,
    }

    #[cfg(all(feature = "std", feature = "tracing"))]
    let _guard = trace();

    test![UuidAdapter { uuid: Uuid::new_v4() }];
    test![UuidAdapter { uuid: Uuid::new_v4() }];
}
