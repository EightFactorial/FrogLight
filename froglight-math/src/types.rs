cfg_select! {
    feature = "std" => {
        pub(crate) use std::sync::LazyLock;
    }
    feature = "once_cell" => {
        pub(crate) use once_cell::sync::Lazy as LazyLock;
    }
    _ => {
        compile_error!("Either the `std` or `once_cell` feature must be enabled for `LazyLock`");
    }
}
