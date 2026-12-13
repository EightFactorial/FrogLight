use async_trait::async_trait;
use froglight_platform::{
    crates::{foldhash::fast::FixedState, uuid::Uuid},
    types::{IndexMap, RwLock},
};
use froglight_player::{profile::PlayerProfile, username::Username};

use crate::{
    api::{ApiError, NetworkApi},
    client::HttpClient,
};

/// An offline mock API that serves provided [`PlayerProfile`]s.
///
/// Does not make any network requests.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Offline;

/// The [`Offline`] API endpoint for querying player profiles.
static PROFILE_ENDPOINT: RwLock<IndexMap<Uuid, PlayerProfile, FixedState>> =
    RwLock::new(IndexMap::with_hasher(FixedState::with_seed(3)));

/// The [`Offline`] API endpoint for querying usernames by UUID.
static USERNAME_ENDPOINT: RwLock<IndexMap<Uuid, Username, FixedState>> =
    RwLock::new(IndexMap::with_hasher(FixedState::with_seed(63)));

/// The [`Offline`] API endpoint for querying UUIDs by username.
static UUID_ENDPOINT: RwLock<IndexMap<Username, Uuid, FixedState>> =
    RwLock::new(IndexMap::with_hasher(FixedState::with_seed(127)));

impl Offline {
    /// Insert a [`PlayerProfile`] into the [`Offline`] API's internal storage.
    ///
    /// # Errors
    ///
    /// Returns the given profile if one with a matching UUID or username
    /// already exists.
    pub fn insert_profile(profile: PlayerProfile) -> Result<(), PlayerProfile> {
        let uuid = *profile.uuid();
        let username = profile.username();

        let mut uuid_endpoint = UUID_ENDPOINT.upgradable_read();
        let mut username_endpoint = USERNAME_ENDPOINT.upgradable_read();
        let mut profile_endpoint = PROFILE_ENDPOINT.upgradable_read();

        if uuid_endpoint.contains_key(username)
            || username_endpoint.contains_key(&uuid)
            || profile_endpoint.contains_key(&uuid)
        {
            Err(profile)
        } else {
            uuid_endpoint.with_upgraded(|e| e.insert(username.clone(), uuid));
            username_endpoint.with_upgraded(|e| e.insert(uuid, username.clone()));
            profile_endpoint.with_upgraded(|e| e.insert(uuid, profile));

            Ok(())
        }
    }

    /// Get a [`PlayerProfile`] from the [`Offline`] API's internal storage.
    #[must_use]
    pub fn get_uuid(uuid: Uuid) -> Option<PlayerProfile> {
        PROFILE_ENDPOINT.read().get(&uuid).cloned()
    }

    /// Get a [`PlayerProfile`] from the [`Offline`] API's internal storage.
    #[must_use]
    pub fn get_username(username: &str) -> Option<PlayerProfile> {
        let uuid = *UUID_ENDPOINT.read().get(username)?;
        PROFILE_ENDPOINT.read().get(&uuid).cloned()
    }

    /// Remove a [`PlayerProfile`] from the [`Offline`] API's internal storage.
    ///
    /// Returns the removed [`PlayerProfile`] if it existed.
    pub fn remove_uuid(uuid: Uuid) -> Option<PlayerProfile> {
        let profile = PROFILE_ENDPOINT.write().shift_remove(&uuid)?;
        USERNAME_ENDPOINT.write().shift_remove(&uuid);
        UUID_ENDPOINT.write().shift_remove(profile.username());
        Some(profile)
    }

    /// Remove a [`PlayerProfile`] from the [`Offline`] API's internal storage.
    ///
    /// Returns the removed [`PlayerProfile`] if it existed.
    pub fn remove_username(username: &str) -> Option<PlayerProfile> {
        let uuid = *UUID_ENDPOINT.read().get(username)?;
        let profile = PROFILE_ENDPOINT.write().shift_remove(&uuid)?;
        USERNAME_ENDPOINT.write().shift_remove(&uuid);
        Some(profile)
    }
}

#[async_trait]
impl NetworkApi for Offline {
    async fn query_uuid(
        &self,
        username: &str,
        _client: &HttpClient,
    ) -> Result<Option<Uuid>, ApiError> {
        Ok(Self::get_username(username).map(|profile| *profile.uuid()))
    }

    async fn query_username(
        &self,
        uuid: Uuid,
        _client: &HttpClient,
    ) -> Result<Option<Username>, ApiError> {
        Ok(Self::get_uuid(uuid).map(|profile| profile.username().clone()))
    }

    async fn query_profile(
        &self,
        uuid: Uuid,
        _client: &HttpClient,
    ) -> Result<Option<PlayerProfile>, ApiError> {
        Ok(Self::get_uuid(uuid))
    }
}
