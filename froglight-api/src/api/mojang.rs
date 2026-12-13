use async_trait::async_trait;
use froglight_platform::crates::{serde::Deserialize, uuid::Uuid};
use froglight_player::{
    prelude::{PlayerProfile, Username},
    profile::ProfileProperty,
};

use crate::{
    api::{ApiError, NetworkApi},
    client::{GetOptions, HttpClient, HttpError},
};

/// The standard, default [`NetworkApi`].
///
/// Uses Mojang's official API endpoints.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mojang;

impl Mojang {
    /// The [`Mojang`] API endpoint for querying player profiles.
    pub const PROFILE_ENDPOINT: &'static str =
        "https://sessionserver.mojang.com/session/minecraft/profile";
    /// The [`Mojang`] API endpoint for querying usernames by UUID.
    pub const USERNAME_ENDPOINT: &'static str =
        "https://sessionserver.mojang.com/session/minecraft/profile";
    /// The [`Mojang`] API endpoint for querying UUIDs by username.
    pub const UUID_ENDPOINT: &'static str = "https://api.mojang.com/users/profiles/minecraft";
}

#[async_trait]
impl NetworkApi for Mojang {
    async fn query_uuid(
        &self,
        username: &str,
        client: &HttpClient,
    ) -> Result<Option<Uuid>, ApiError> {
        let url = format!("{}/{username}", Self::UUID_ENDPOINT);
        match client.get(&url, GetOptions {}).await {
            // Note: Mojang returns a 404 for non-existent usernames.
            Ok(response) if response.status == 404 => Ok(None),
            Err(HttpError::Http(404)) => Ok(None),

            Ok(response) => {
                let NameAndUuid { uuid, .. } = response.as_json()?;

                Ok(Some(uuid))
            }
            Err(err) => Err(ApiError::Http(err)),
        }
    }

    async fn query_username(
        &self,
        uuid: Uuid,
        client: &HttpClient,
    ) -> Result<Option<Username>, ApiError> {
        let url = format!("{}/{uuid}?unsigned=false", Self::USERNAME_ENDPOINT);
        match client.get(&url, GetOptions {}).await {
            // Note: Mojang returns a 404 for non-existent UUIDs.
            Ok(response) if response.status == 404 => Ok(None),
            Err(HttpError::Http(404)) => Ok(None),

            Ok(response) => {
                let NameAndUuid { name, .. } = response.as_json()?;

                Ok(Some(name))
            }
            Err(err) => Err(ApiError::Http(err)),
        }
    }

    async fn query_profile(
        &self,
        uuid: Uuid,
        client: &HttpClient,
    ) -> Result<Option<PlayerProfile>, ApiError> {
        let url = format!("{}/{uuid}?unsigned=false", Self::PROFILE_ENDPOINT);
        match client.get(&url, GetOptions {}).await {
            // Note: Mojang returns a 204 for non-existent profiles.
            Ok(response) if response.status == 204 => Ok(None),
            Err(HttpError::Http(204)) => Ok(None),

            Ok(response) => {
                let api_profile = response.as_json::<ApiProfile>()?;

                let mut profile = PlayerProfile::new(api_profile.uuid, api_profile.name);
                for property in api_profile.properties {
                    profile.properties_mut().insert(
                        property.name,
                        ProfileProperty { value: property.value, signature: property.signature },
                    );
                }

                Ok(Some(profile))
            }
            Err(err) => Err(ApiError::Http(err)),
        }
    }
}

// -------------------------------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(crate = "froglight_platform::crates::serde")]
struct NameAndUuid {
    #[serde(rename = "id")]
    uuid: Uuid,
    name: Username,
}

#[derive(Deserialize)]
#[serde(crate = "froglight_platform::crates::serde")]
struct ApiProfile {
    #[serde(rename = "id")]
    uuid: Uuid,
    name: Username,
    properties: Vec<ApiProfileProperty>,
}
#[derive(Deserialize)]
#[serde(crate = "froglight_platform::crates::serde")]
struct ApiProfileProperty {
    name: String,
    value: String,
    signature: Option<String>,
}
