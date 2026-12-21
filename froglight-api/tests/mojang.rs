//! TODO

use async_io::block_on;
use froglight_api::{
    api::{ClientApi, Mojang},
    player::PlayerTextureProperty,
    prelude::*,
};
use froglight_platform::crates::uuid::Uuid;
use froglight_player::prelude::Username;
use ureq::{Agent, config::Config, unversioned::transport::DefaultConnector};

fn api() -> (ClientApi, HttpClient) {
    #[cfg(feature = "bevy")]
    bevy_tasks::IoTaskPool::get_or_init(|| {
        bevy_tasks::TaskPoolBuilder::new().num_threads(2).build()
    });

    let resolver = DnsResolver::default();
    #[cfg(feature = "tracing")]
    tracing::info!("Using resolver: {:?}", resolver.resolver_identifier());

    let client = HttpClient::new(Agent::with_parts(
        Config::default(),
        DefaultConnector::default(),
        resolver.clone(),
    ));
    #[cfg(feature = "tracing")]
    tracing::info!("Using client: {:?}", client.client_identifier());

    (ClientApi::new(Mojang), client)
}

#[cfg(feature = "tracing")]
fn trace() -> tracing::subscriber::DefaultGuard {
    use tracing_subscriber::{EnvFilter, prelude::*};
    let subscriber = tracing_subscriber::registry()
        .with(EnvFilter::from_default_env())
        .with(tracing_subscriber::fmt::layer().with_test_writer());
    tracing::subscriber::set_default(subscriber)
}

// -------------------------------------------------------------------------------------------------

#[test]
fn player_uuid() {
    const INPUT: &str = "Mr_Sus_";
    const EXPECTED: Uuid = Uuid::from_u128_le(0xC36F_8F4B_76C8_DCAE_DF4B_6ACB_AB97_2F35);

    #[cfg(feature = "tracing")]
    let _guard = trace();
    let (api, client) = api();
    let uuid = block_on(api.query_uuid(INPUT, &client)).unwrap();
    assert_eq!(uuid, Some(EXPECTED), "Got \"{uuid:?}\", expected \"Some({EXPECTED})\"");
}

#[test]
fn player_username() {
    const INPUT: Uuid = Uuid::from_u128_le(0xC36F_8F4B_76C8_DCAE_DF4B_6ACB_AB97_2F35);
    const EXPECTED: &str = "Mr_Sus_";

    #[cfg(feature = "tracing")]
    let _guard = trace();
    let (api, client) = api();
    let username = block_on(api.query_username(INPUT, &client)).unwrap();
    assert_eq!(
        username.as_ref().map(Username::as_str),
        Some(EXPECTED),
        "Got \"{username:?}\", expected \"Some({EXPECTED})\""
    );
}

#[test]
fn player_profile() {
    const INPUT: Uuid = Uuid::from_u128_le(0xC36F_8F4B_76C8_DCAE_DF4B_6ACB_AB97_2F35);
    const EXPECTED: &str = "Mr_Sus_";

    #[cfg(feature = "tracing")]
    let _guard = trace();
    let (api, client) = api();
    let profile = block_on(api.query_profile(INPUT, &client)).unwrap();
    assert_eq!(
        profile.as_ref().map(|p| p.username().as_str()),
        Some(EXPECTED),
        "Got \"{profile:?}\", expected \"Some({EXPECTED:?})\""
    );
    let profile = profile.unwrap();

    let property = profile.properties().get_property::<PlayerTextureProperty>().unwrap();
    assert_eq!(
        property.as_ref().map(|p| p.profile_name.as_str()),
        Some(EXPECTED),
        "Texture doesn't belong to the expected user?!"
    );
}
