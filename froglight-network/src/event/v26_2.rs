//! [`EventVersion`] implementation for [`V26_2`].
#![expect(clippy::too_many_lines, reason = "Huge match statements for packet/event conversion")]
#![expect(unreachable_code, unused_variables, reason = "WIP")]

use froglight_common::version::V26_2;
use froglight_packet::{
    common::entity_data::SetEntityBundle,
    generated::v26_2::{
        configuration::{
            ClearDialogS2CPacket as LoginClearDialogS2CPacket, ClientInformationC2SPacket,
            ClientboundPackets as ConfigClientboundPackets,
            CookieResponseC2SPacket as ConfigCookieResponseC2SPacket,
            CustomPayloadC2SPacket as ConfigCustomPayloadC2SPacket,
            CustomPayloadS2CPacket as ConfigCustomPayloadS2CPacket,
            DisconnectS2CPacket as ConfigDisconnectS2CPacket, FinishConfigurationC2SPacket,
            FinishConfigurationS2CPacket, KeepAliveC2SPacket,
            KeepAliveS2CPacket as ConfigKeepAliveS2CPacket, PingS2CPacket,
            PongC2SPacket as ConfigPongC2SPacket, RegistryDataS2CPacket, SelectKnownPacksC2SPacket,
            SelectKnownPacksS2CPacket, ServerboundPackets as ConfigServerboundPackets,
            StoreCookieS2CPacket as ConfigStoreCookieS2CPacket,
            UpdateTagsS2CPacket as ConfigUpdateTagsS2CPacket,
        },
        handshake::{IntentionC2SPacket, ServerboundPackets as HandshakeServerboundPackets},
        login::{
            ClientboundPackets as LoginClientboundPackets,
            CookieRequestS2CPacket as LoginCookieRequestS2CPacket,
            CookieResponseC2SPacket as LoginCookieResponseC2SPacket, CustomQueryAnswerC2SPacket,
            CustomQueryS2CPacket, HelloC2SPacket, LoginAcknowledgedC2SPacket,
            LoginDisconnectS2CPacket, LoginFinishedS2CPacket,
            ServerboundPackets as LoginServerboundPackets,
        },
        play::{
            AcceptTeleportationC2SPacket, AddEntityS2CPacket, BlockUpdateS2CPacket,
            BundleDelimiterS2CPacket, ChunkBatchFinishedS2CPacket, ChunkBatchReceivedC2SPacket,
            ChunkBatchStartS2CPacket, ClearDialogS2CPacket as PlayClearDialogS2CPacket,
            ClientboundPackets as PlayClientboundPackets,
            CustomPayloadS2CPacket as PlayCustomPayloadS2CPacket,
            DisconnectS2CPacket as PlayDisconnectS2CPacket, EntityPositionSyncS2CPacket,
            ForgetLevelChunkS2CPacket, KeepAliveC2SPacket as PlayKeepAliveC2SPacket,
            KeepAliveS2CPacket as PlayKeepAliveS2CPacket, LevelChunkWithLightS2CPacket,
            LoginS2CPacket, MoveEntityPosRotS2CPacket, MoveEntityPosS2CPacket,
            MoveEntityRotS2CPacket, PingRequestC2SPacket as PlayPingRequestC2SPacket,
            PlayerPositionS2CPacket, PongC2SPacket as PlayPongC2SPacket,
            PongResponseS2CPacket as PlayPongResponseS2CPacket, RemoveEntitiesS2CPacket,
            ServerboundPackets as PlayServerboundPackets, SetEntityMotionS2CPacket,
            TeleportEntityS2CPacket,
        },
    },
    prelude::packet::v26_2::play::LightUpdateS2CPacket,
    version::{Clientbound, Serverbound, VersionPacket},
};
use froglight_player::{profile::PlayerProfile, username::Username};
use froglight_world::prelude::ChunkPos;

use crate::{
    connection::ConnectionError,
    event::{
        EventVersion,
        enums::{
            ClientboundConfigEvent, ClientboundLoginEvent, ClientboundPlayEvent,
            ServerboundConfigEvent, ServerboundHandshakeEvent, ServerboundLoginEvent,
            ServerboundPlayEvent,
        },
    },
    prelude::*,
};

impl EventVersion for V26_2 {
    fn client_event_to_packet(
        event: ClientboundEventEnum,
    ) -> Result<Option<VersionPacket<Self, Clientbound>>, ConnectionError> {
        match event {
            ClientboundEventEnum::Status(_status) => todo!(),

            ClientboundEventEnum::Login(login) => match login {
                ClientboundLoginEvent::CompressionThreshold(_) => Ok(None),
                ClientboundLoginEvent::CookieRequest(identifier) => {
                    let packet = LoginCookieRequestS2CPacket { cookie: identifier };
                    Ok(Some(VersionPacket::Login(LoginClientboundPackets::CookieRequest(packet))))
                }
                ClientboundLoginEvent::CustomPayload(query_id, identifier, payload) => {
                    let packet = CustomQueryS2CPacket { query_id, identifier, payload };
                    Ok(Some(VersionPacket::Login(LoginClientboundPackets::CustomQuery(packet))))
                }
                ClientboundLoginEvent::Disconnect(event) => {
                    let packet = LoginDisconnectS2CPacket::new(event);
                    Ok(Some(VersionPacket::Login(LoginClientboundPackets::LoginDisconnect(packet))))
                }
                ClientboundLoginEvent::EncryptionRequest() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Login(LoginClientboundPackets::Hello(packet))))
                }
                ClientboundLoginEvent::LoginFinished() => {
                    let event = PlayerProfile::new_offline(Username::new_from("Steve")); // TODO: Delete
                    let packet = LoginFinishedS2CPacket::new(event);
                    Ok(Some(VersionPacket::Login(LoginClientboundPackets::LoginFinished(packet))))
                }
            },

            ClientboundEventEnum::Config(config) => match config {
                ClientboundConfigEvent::Disconnect(reason) => Ok(Some(VersionPacket::Config(
                    ConfigClientboundPackets::Disconnect(ConfigDisconnectS2CPacket { reason }),
                ))),
                ClientboundConfigEvent::Transfer() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::Transfer(packet))))
                }
                ClientboundConfigEvent::KeepAlive(id) => {
                    let packet = ConfigKeepAliveS2CPacket { id };
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::KeepAlive(packet))))
                }
                ClientboundConfigEvent::Ping(id) => {
                    let packet = PingS2CPacket { id };
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::Ping(packet))))
                }
                ClientboundConfigEvent::ResetChat => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::ResetChat(packet))))
                }
                ClientboundConfigEvent::KnownResourcePacks(known) => {
                    let packet = SelectKnownPacksS2CPacket { known };
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::SelectKnownPacks(
                        packet,
                    ))))
                }
                ClientboundConfigEvent::ResourcePackPush() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::ResourcePackPush(
                        packet,
                    ))))
                }
                ClientboundConfigEvent::ResourcePackPop() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::ResourcePackPop(
                        packet,
                    ))))
                }
                ClientboundConfigEvent::RegistryData(registry, payload) => {
                    let packet = RegistryDataS2CPacket { registry, payload };
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::RegistryData(packet))))
                }
                ClientboundConfigEvent::EnabledFeatures() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(
                        ConfigClientboundPackets::UpdateEnabledFeatures(packet),
                    )))
                }
                ClientboundConfigEvent::UpdateTags(tags) => {
                    let packet = ConfigUpdateTagsS2CPacket { tags };
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::UpdateTags(packet))))
                }
                ClientboundConfigEvent::ServerLinks() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::ServerLinks(packet))))
                }
                ClientboundConfigEvent::CodeOfConduct() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::CodeOfConduct(packet))))
                }
                ClientboundConfigEvent::CustomReportDetails() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::CustomReportDetails(
                        packet,
                    ))))
                }
                ClientboundConfigEvent::CustomPayload(identifier, buffer) => {
                    let packet = ConfigCustomPayloadS2CPacket { identifier, buffer };
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::CustomPayload(packet))))
                }
                ClientboundConfigEvent::CookieRequest(identifier) => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::CookieRequest(packet))))
                }
                ClientboundConfigEvent::StoreCookie(cookie, payload) => {
                    let packet = ConfigStoreCookieS2CPacket { cookie, payload };
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::StoreCookie(packet))))
                }
                ClientboundConfigEvent::ShowDialog() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(ConfigClientboundPackets::ShowDialog(packet))))
                }
                ClientboundConfigEvent::ClearDialog => Ok(Some(VersionPacket::Config(
                    ConfigClientboundPackets::ClearDialog(LoginClearDialogS2CPacket),
                ))),
                ClientboundConfigEvent::FinishConfig => Ok(Some(VersionPacket::Config(
                    ConfigClientboundPackets::FinishConfiguration(FinishConfigurationS2CPacket {}),
                ))),
            },

            ClientboundEventEnum::Play(play) => match play {
                ClientboundPlayEvent::ActionBarText() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetActionBarText(packet))))
                }
                ClientboundPlayEvent::AddEntity(entity_data) => {
                    let packet = AddEntityS2CPacket(entity_data);
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::AddEntity(packet))))
                }
                ClientboundPlayEvent::Animate() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::Animate(packet))))
                }
                ClientboundPlayEvent::AwardStats() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::AwardStats(packet))))
                }
                ClientboundPlayEvent::BlockChangedAck() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::BlockChangedAck(packet))))
                }
                ClientboundPlayEvent::BlockDestruction() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::BlockDestruction(packet))))
                }
                ClientboundPlayEvent::BlockEntityData() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::BlockEntityData(packet))))
                }
                ClientboundPlayEvent::BlockEvent() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::BlockEvent(packet))))
                }
                ClientboundPlayEvent::BlockUpdate(position, block_id) => {
                    let packet = BlockUpdateS2CPacket { position, block_id };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::BlockUpdate(packet))))
                }
                ClientboundPlayEvent::BossEvent() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::BossEvent(packet))))
                }
                ClientboundPlayEvent::BundleDelimiter => Ok(Some(VersionPacket::Play(
                    PlayClientboundPackets::BundleDelimiter(BundleDelimiterS2CPacket),
                ))),
                ClientboundPlayEvent::ChangeDifficulty() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ChangeDifficulty(packet))))
                }
                ClientboundPlayEvent::ChatSuggestions() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::CustomChatCompletions(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::ChunkBatchFinished(batch_size) => {
                    let packet = ChunkBatchFinishedS2CPacket { batch_size };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ChunkBatchFinished(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::ChunkBatchStart => Ok(Some(VersionPacket::Play(
                    PlayClientboundPackets::ChunkBatchStart(ChunkBatchStartS2CPacket),
                ))),
                ClientboundPlayEvent::ChunkBiomes() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ChunksBiomes(packet))))
                }
                ClientboundPlayEvent::ChunkCacheCenter() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetChunkCacheCenter(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::ChunkCacheRadius() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetChunkCacheRadius(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::ChunkSectionUpdate() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SectionBlocksUpdate(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::ChunkWithLight(pos, chunk_data, light_data) => {
                    let packet = LevelChunkWithLightS2CPacket {
                        chunk_x: pos.x(),
                        chunk_z: pos.z(),
                        chunk_data,
                        light_data,
                    };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::LevelChunkWithLight(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::ClearDialog => Ok(Some(VersionPacket::Play(
                    PlayClientboundPackets::ClearDialog(PlayClearDialogS2CPacket),
                ))),
                ClientboundPlayEvent::ClearTitles() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ClearTitles(packet))))
                }
                ClientboundPlayEvent::CommandSuggestions() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::CommandSuggestions(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::Commands() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::Commands(packet))))
                }
                ClientboundPlayEvent::ContainerClose() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ContainerClose(packet))))
                }
                ClientboundPlayEvent::ContainerContent() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ContainerSetContent(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::ContainerData() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ContainerSetData(packet))))
                }
                ClientboundPlayEvent::ContainerSlot() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ContainerSetSlot(packet))))
                }
                ClientboundPlayEvent::CookieRequest() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::CookieRequest(packet))))
                }
                ClientboundPlayEvent::Cooldown() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::Cooldown(packet))))
                }
                ClientboundPlayEvent::CustomPayload(identifier, buffer) => {
                    let packet = PlayCustomPayloadS2CPacket { identifier, buffer };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::CustomPayload(packet))))
                }
                ClientboundPlayEvent::CustomReportDetails() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::CustomReportDetails(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::DamageEvent() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::DamageEvent(packet))))
                }
                ClientboundPlayEvent::DebugBlock() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::DebugBlockValue(packet))))
                }
                ClientboundPlayEvent::DebugChunk() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::DebugChunkValue(packet))))
                }
                ClientboundPlayEvent::DebugEntity() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::DebugEntityValue(packet))))
                }
                ClientboundPlayEvent::DebugEvent() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::DebugEvent(packet))))
                }
                ClientboundPlayEvent::DebugSample() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::DebugSample(packet))))
                }
                ClientboundPlayEvent::DeleteChat() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::DeleteChat(packet))))
                }
                ClientboundPlayEvent::Disconnect(reason) => {
                    let packet = PlayDisconnectS2CPacket { reason };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::Disconnect(packet))))
                }
                ClientboundPlayEvent::DisguisedChat() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::DisguisedChat(packet))))
                }
                ClientboundPlayEvent::DiskSpaceWarning() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::LowDiskSpaceWarning(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::EntityEvent() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::EntityEvent(packet))))
                }
                ClientboundPlayEvent::EntityPosition(entity_id, data, on_ground) => {
                    let packet = EntityPositionSyncS2CPacket { entity_id, data, on_ground };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::EntityPositionSync(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::Explode() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::Explode(packet))))
                }
                ClientboundPlayEvent::ForgetChunk(chunkpos) => {
                    let packet = ForgetLevelChunkS2CPacket(chunkpos);
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ForgetLevelChunk(packet))))
                }
                ClientboundPlayEvent::GameEvent() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::GameEvent(packet))))
                }
                ClientboundPlayEvent::GameRule() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::GameRuleValues(packet))))
                }
                ClientboundPlayEvent::GameTestHighlight() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::GameTestHighlightPos(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::GhostRecipe() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::PlaceGhostRecipe(packet))))
                }
                ClientboundPlayEvent::HurtAnimation() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::HurtAnimation(packet))))
                }
                ClientboundPlayEvent::InitializeBorder() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::InitializeBorder(packet))))
                }
                ClientboundPlayEvent::KeepAlive(id) => {
                    let packet = PlayKeepAliveS2CPacket { id };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::KeepAlive(packet))))
                }
                ClientboundPlayEvent::LevelEvent() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::LevelEvent(packet))))
                }
                ClientboundPlayEvent::LevelParticles() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::LevelParticles(packet))))
                }
                ClientboundPlayEvent::LightUpdate(chunkpos, light_data) => {
                    let packet = LightUpdateS2CPacket {
                        chunk_x: chunkpos.x(),
                        chunk_z: chunkpos.z(),
                        light_data,
                    };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::LightUpdate(packet))))
                }
                ClientboundPlayEvent::Login(content) => {
                    let packet = LoginS2CPacket(content);
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::Login(packet))))
                }
                ClientboundPlayEvent::MapItemData() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::MapItemData(packet))))
                }
                ClientboundPlayEvent::MerchantOffers() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::MerchantOffers(packet))))
                }
                ClientboundPlayEvent::MountScreen() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::MountScreenOpen(packet))))
                }
                ClientboundPlayEvent::MoveEntityPos(data)
                | ClientboundPlayEvent::MoveEntityPosRot(data)
                | ClientboundPlayEvent::MoveEntityRot(data) => match (data.delta, data.rotation) {
                    (Some(delta), None) => Ok(Some(VersionPacket::Play(
                        PlayClientboundPackets::MoveEntityPos(MoveEntityPosS2CPacket {
                            delta,
                            entity_id: data.entity_id,
                            on_ground: data.on_ground,
                        }),
                    ))),
                    (Some(delta), Some(rot)) => Ok(Some(VersionPacket::Play(
                        PlayClientboundPackets::MoveEntityPosRot(MoveEntityPosRotS2CPacket {
                            delta,
                            entity_id: data.entity_id,
                            yaw: rot.into_steps().0,
                            pitch: rot.into_steps().1,
                            on_ground: data.on_ground,
                        }),
                    ))),
                    (None, Some(rot)) => Ok(Some(VersionPacket::Play(
                        PlayClientboundPackets::MoveEntityRot(MoveEntityRotS2CPacket {
                            entity_id: data.entity_id,
                            yaw: rot.into_steps().0,
                            pitch: rot.into_steps().1,
                            on_ground: data.on_ground,
                        }),
                    ))),
                    _ => {
                        #[cfg(feature = "tracing")]
                        tracing::warn!(
                            target: "froglight_network",
                            "Invalid EntityPositionData, requires either delta or rotation!"
                        );
                        Err(ConnectionError::UnknownPacket)
                    }
                },
                ClientboundPlayEvent::MoveMinecartTrack() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::MoveMinecartAlongTrack(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::MoveVehicle() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::MoveVehicle(packet))))
                }
                ClientboundPlayEvent::OpenBook() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::OpenBook(packet))))
                }
                ClientboundPlayEvent::OpenScreen() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::OpenScreen(packet))))
                }
                ClientboundPlayEvent::OpenSignEditor() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::OpenSignEditor(packet))))
                }
                ClientboundPlayEvent::Ping(id) => {
                    let packet = PlayPongResponseS2CPacket { id };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::PongResponse(packet))))
                }
                ClientboundPlayEvent::PlayerAbilities() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::PlayerAbilities(packet))))
                }
                ClientboundPlayEvent::PlayerChat() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::PlayerChat(packet))))
                }
                ClientboundPlayEvent::PlayerCombatEnd() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::PlayerCombatEnd(packet))))
                }
                ClientboundPlayEvent::PlayerCombatEnter() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::PlayerCombatEnter(packet))))
                }
                ClientboundPlayEvent::PlayerCombatKill() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::PlayerCombatKill(packet))))
                }
                ClientboundPlayEvent::PlayerInfoRemove() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::PlayerInfoRemove(packet))))
                }
                ClientboundPlayEvent::PlayerInfoUpdate() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::PlayerInfoUpdate(packet))))
                }
                ClientboundPlayEvent::PlayerLookAt() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::PlayerLookAt(packet))))
                }
                ClientboundPlayEvent::PlayerPosition(teleport_id, data, relative) => {
                    let packet = PlayerPositionS2CPacket { teleport_id, data, relative };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::PlayerPosition(packet))))
                }
                ClientboundPlayEvent::PlayerRotation() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::PlayerRotation(packet))))
                }
                ClientboundPlayEvent::Pong(id) => Ok(Some(VersionPacket::Play(
                    PlayClientboundPackets::PongResponse(PlayPongResponseS2CPacket { id }),
                ))),
                ClientboundPlayEvent::ProjectilePower() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ProjectilePower(packet))))
                }
                ClientboundPlayEvent::RecipeBookAdd() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::RecipeBookAdd(packet))))
                }
                ClientboundPlayEvent::RecipeBookRemove() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::RecipeBookRemove(packet))))
                }
                ClientboundPlayEvent::RecipeBookSettings() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::RecipeBookSettings(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::RemoveEntities(entities) => {
                    let packet = RemoveEntitiesS2CPacket { entities };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::RemoveEntities(packet))))
                }
                ClientboundPlayEvent::RemoveMobEffect() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::RemoveMobEffect(packet))))
                }
                ClientboundPlayEvent::ResetScore() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ResetScore(packet))))
                }
                ClientboundPlayEvent::ResourcePackPop() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ResourcePackPop(packet))))
                }
                ClientboundPlayEvent::ResourcePackPush() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ResourcePackPush(packet))))
                }
                ClientboundPlayEvent::Respawn() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::Respawn(packet))))
                }
                ClientboundPlayEvent::RotateHead() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::RotateHead(packet))))
                }
                ClientboundPlayEvent::SelectAdvancementTab() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SelectAdvancementsTab(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::ServerData() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ServerData(packet))))
                }
                ClientboundPlayEvent::ServerLinks() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ServerLinks(packet))))
                }
                ClientboundPlayEvent::SetBorderCenter() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetBorderCenter(packet))))
                }
                ClientboundPlayEvent::SetBorderLerpSize() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetBorderLerpSize(packet))))
                }
                ClientboundPlayEvent::SetBorderSize() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetBorderSize(packet))))
                }
                ClientboundPlayEvent::SetBorderWarningDelay() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetBorderWarningDelay(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::SetBorderWarningDistance() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetBorderWarningDistance(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::SetCamera() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetCamera(packet))))
                }
                ClientboundPlayEvent::SetCursorItem() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetCursorItem(packet))))
                }
                ClientboundPlayEvent::SetDefaultSpawn() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetDefaultSpawnPosition(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::SetDisplayObjective() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetDisplayObjective(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::SetEntityData(_data) => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetEntityData(packet))))
                }
                ClientboundPlayEvent::SetEntityLink() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetEntityLink(packet))))
                }
                ClientboundPlayEvent::SetEntityMotion(entity_id, delta) => {
                    let packet = SetEntityMotionS2CPacket { entity_id, delta };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetEntityMotion(packet))))
                }
                ClientboundPlayEvent::SetEquipment() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetEquipment(packet))))
                }
                ClientboundPlayEvent::SetExperience() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetExperience(packet))))
                }
                ClientboundPlayEvent::SetHealth() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetHealth(packet))))
                }
                ClientboundPlayEvent::SetHeldSlot() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetHeldSlot(packet))))
                }
                ClientboundPlayEvent::SetObjective() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetObjective(packet))))
                }
                ClientboundPlayEvent::SetPassengers() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetPassengers(packet))))
                }
                ClientboundPlayEvent::SetPlayerInventory() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetPlayerInventory(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::SetPlayerTeam() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetPlayerTeam(packet))))
                }
                ClientboundPlayEvent::SetScore() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetScore(packet))))
                }
                ClientboundPlayEvent::SetSimulationDistance() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetSimulationDistance(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::SetSubtitleText() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetSubtitleText(packet))))
                }
                ClientboundPlayEvent::SetTime() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetTime(packet))))
                }
                ClientboundPlayEvent::SetTitleAnimation() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetTitlesAnimation(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::SetTitleText() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SetTitleText(packet))))
                }
                ClientboundPlayEvent::ShowDialog() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::ShowDialog(packet))))
                }
                ClientboundPlayEvent::Sound() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::Sound(packet))))
                }
                ClientboundPlayEvent::SoundEntity() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SoundEntity(packet))))
                }
                ClientboundPlayEvent::StartConfiguration => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::StartConfiguration(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::StopSound() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::StopSound(packet))))
                }
                ClientboundPlayEvent::StoreCookie() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::StoreCookie(packet))))
                }
                ClientboundPlayEvent::SystemChat() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::SystemChat(packet))))
                }
                ClientboundPlayEvent::TabList() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::TabList(packet))))
                }
                ClientboundPlayEvent::TagQuery() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::TagQuery(packet))))
                }
                ClientboundPlayEvent::TakeItemEntity() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::TakeItemEntity(packet))))
                }
                ClientboundPlayEvent::TeleportEntity(entity_id, data, relative, on_ground) => {
                    let packet = TeleportEntityS2CPacket { entity_id, data, relative, on_ground };
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::TeleportEntity(packet))))
                }
                ClientboundPlayEvent::TestBlockStatus() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::TestInstanceBlockStatus(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::TickingState() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::TickingState(packet))))
                }
                ClientboundPlayEvent::TickingStep() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::TickingStep(packet))))
                }
                ClientboundPlayEvent::Transfer() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::Transfer(packet))))
                }
                ClientboundPlayEvent::UpdateAdvancements() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::UpdateAdvancements(
                        packet,
                    ))))
                }
                ClientboundPlayEvent::UpdateAttributes() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::UpdateAttributes(packet))))
                }
                ClientboundPlayEvent::UpdateMobEffect() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::UpdateMobEffect(packet))))
                }
                ClientboundPlayEvent::UpdateRecipes() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::UpdateRecipes(packet))))
                }
                ClientboundPlayEvent::UpdateTags() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::UpdateTags(packet))))
                }
                ClientboundPlayEvent::Waypoint() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayClientboundPackets::Waypoint(packet))))
                }
            },
        }
    }

    fn client_packet_to_event(
        packet: VersionPacket<Self, Clientbound>,
    ) -> Result<Option<ClientboundEventEnum>, ConnectionError> {
        match packet {
            // Technically unreachable as there are no clientbound handshake
            // packets
            VersionPacket::Handshake(_) => Ok(None),

            VersionPacket::Status(_status) => {
                todo!()
            }

            VersionPacket::Login(login) => match login {
                LoginClientboundPackets::LoginDisconnect(packet) => Ok(Some(
                    ClientboundEventEnum::Login(ClientboundLoginEvent::Disconnect(packet.reason)),
                )),
                LoginClientboundPackets::Hello(_packet) => Ok(Some(ClientboundEventEnum::Login(
                    ClientboundLoginEvent::EncryptionRequest(),
                ))),
                LoginClientboundPackets::LoginFinished(packet) => {
                    Ok(Some(ClientboundEventEnum::Login(ClientboundLoginEvent::LoginFinished(
                        // packet.profile,
                    ))))
                }
                LoginClientboundPackets::LoginCompression(_) => Ok(None),
                LoginClientboundPackets::CustomQuery(packet) => {
                    Ok(Some(ClientboundEventEnum::Login(ClientboundLoginEvent::CustomPayload(
                        packet.query_id,
                        packet.identifier,
                        packet.payload,
                    ))))
                }
                LoginClientboundPackets::CookieRequest(packet) => {
                    Ok(Some(ClientboundEventEnum::Login(ClientboundLoginEvent::CookieRequest(
                        packet.cookie,
                    ))))
                }
            },

            VersionPacket::Config(config) => match config {
                ConfigClientboundPackets::CookieRequest(packet) => {
                    Ok(Some(ClientboundEventEnum::Config(ClientboundConfigEvent::CookieRequest(
                        packet.cookie,
                    ))))
                }
                ConfigClientboundPackets::CustomPayload(packet) => {
                    Ok(Some(ClientboundEventEnum::Config(ClientboundConfigEvent::CustomPayload(
                        packet.identifier,
                        packet.buffer,
                    ))))
                }
                ConfigClientboundPackets::Disconnect(packet) => Ok(Some(
                    ClientboundEventEnum::Config(ClientboundConfigEvent::Disconnect(packet.reason)),
                )),
                ConfigClientboundPackets::FinishConfiguration(_) => {
                    Ok(Some(ClientboundEventEnum::Config(ClientboundConfigEvent::FinishConfig)))
                }
                ConfigClientboundPackets::KeepAlive(packet) => Ok(Some(
                    ClientboundEventEnum::Config(ClientboundConfigEvent::KeepAlive(packet.id)),
                )),
                ConfigClientboundPackets::Ping(packet) => {
                    Ok(Some(ClientboundEventEnum::Config(ClientboundConfigEvent::Ping(packet.id))))
                }
                ConfigClientboundPackets::ResetChat(_) => {
                    Ok(Some(ClientboundEventEnum::Config(ClientboundConfigEvent::ResetChat)))
                }
                ConfigClientboundPackets::RegistryData(packet) => {
                    Ok(Some(ClientboundEventEnum::Config(ClientboundConfigEvent::RegistryData(
                        packet.registry,
                        packet.payload,
                    ))))
                }
                ConfigClientboundPackets::ResourcePackPop(_packet) => Ok(Some(
                    ClientboundEventEnum::Config(ClientboundConfigEvent::ResourcePackPop()),
                )),
                ConfigClientboundPackets::ResourcePackPush(_packet) => Ok(Some(
                    ClientboundEventEnum::Config(ClientboundConfigEvent::ResourcePackPush()),
                )),
                ConfigClientboundPackets::StoreCookie(packet) => {
                    Ok(Some(ClientboundEventEnum::Config(ClientboundConfigEvent::StoreCookie(
                        packet.cookie,
                        packet.payload,
                    ))))
                }
                ConfigClientboundPackets::Transfer(_packet) => {
                    Ok(Some(ClientboundEventEnum::Config(ClientboundConfigEvent::Transfer())))
                }
                ConfigClientboundPackets::UpdateEnabledFeatures(_packet) => Ok(Some(
                    ClientboundEventEnum::Config(ClientboundConfigEvent::EnabledFeatures()),
                )),
                ConfigClientboundPackets::UpdateTags(packet) => Ok(Some(
                    ClientboundEventEnum::Config(ClientboundConfigEvent::UpdateTags(packet.tags)),
                )),
                ConfigClientboundPackets::SelectKnownPacks(packet) => {
                    Ok(Some(ClientboundEventEnum::Config(
                        ClientboundConfigEvent::KnownResourcePacks(packet.known),
                    )))
                }
                ConfigClientboundPackets::CustomReportDetails(_packet) => Ok(Some(
                    ClientboundEventEnum::Config(ClientboundConfigEvent::CustomReportDetails()),
                )),
                ConfigClientboundPackets::ServerLinks(_packet) => {
                    Ok(Some(ClientboundEventEnum::Config(ClientboundConfigEvent::ServerLinks())))
                }
                ConfigClientboundPackets::ClearDialog(_) => {
                    Ok(Some(ClientboundEventEnum::Config(ClientboundConfigEvent::ClearDialog)))
                }
                ConfigClientboundPackets::ShowDialog(_packet) => {
                    Ok(Some(ClientboundEventEnum::Config(ClientboundConfigEvent::ShowDialog())))
                }
                ConfigClientboundPackets::CodeOfConduct(_packet) => {
                    Ok(Some(ClientboundEventEnum::Config(ClientboundConfigEvent::CodeOfConduct())))
                }
            },

            VersionPacket::Play(play) => match play {
                PlayClientboundPackets::BundleDelimiter(_) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::BundleDelimiter)))
                }
                PlayClientboundPackets::AddEntity(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::AddEntity(packet.0))))
                }
                PlayClientboundPackets::Animate(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::Animate())))
                }
                PlayClientboundPackets::AwardStats(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::AwardStats())))
                }
                PlayClientboundPackets::BlockChangedAck(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::BlockChangedAck())))
                }
                PlayClientboundPackets::BlockDestruction(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::BlockDestruction())))
                }
                PlayClientboundPackets::BlockEntityData(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::BlockEntityData())))
                }
                PlayClientboundPackets::BlockEvent(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::BlockEvent())))
                }
                PlayClientboundPackets::BlockUpdate(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::BlockUpdate(
                        packet.position,
                        packet.block_id,
                    ))))
                }
                PlayClientboundPackets::BossEvent(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::BossEvent())))
                }
                PlayClientboundPackets::ChangeDifficulty(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ChangeDifficulty())))
                }
                PlayClientboundPackets::ChunkBatchFinished(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ChunkBatchFinished(
                        packet.batch_size,
                    ))))
                }
                PlayClientboundPackets::ChunkBatchStart(_) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ChunkBatchStart)))
                }
                PlayClientboundPackets::ChunksBiomes(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ChunkBiomes())))
                }
                PlayClientboundPackets::ClearTitles(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ClearTitles())))
                }
                PlayClientboundPackets::CommandSuggestions(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::CommandSuggestions())))
                }
                PlayClientboundPackets::Commands(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::Commands())))
                }
                PlayClientboundPackets::ContainerClose(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ContainerClose())))
                }
                PlayClientboundPackets::ContainerSetContent(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ContainerContent())))
                }
                PlayClientboundPackets::ContainerSetData(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ContainerData())))
                }
                PlayClientboundPackets::ContainerSetSlot(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ContainerSlot())))
                }
                PlayClientboundPackets::CookieRequest(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::CookieRequest())))
                }
                PlayClientboundPackets::Cooldown(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::Cooldown())))
                }
                PlayClientboundPackets::CustomChatCompletions(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ChatSuggestions())))
                }
                PlayClientboundPackets::CustomPayload(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::CustomPayload(
                        packet.identifier,
                        packet.buffer,
                    ))))
                }
                PlayClientboundPackets::DamageEvent(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::DamageEvent())))
                }
                PlayClientboundPackets::DebugBlockValue(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::DebugBlock())))
                }
                PlayClientboundPackets::DebugChunkValue(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::DebugChunk())))
                }
                PlayClientboundPackets::DebugEntityValue(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::DebugEntity())))
                }
                PlayClientboundPackets::DebugEvent(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::DebugEvent())))
                }
                PlayClientboundPackets::DebugSample(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::DebugSample())))
                }
                PlayClientboundPackets::DeleteChat(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::DeleteChat())))
                }
                PlayClientboundPackets::Disconnect(packet) => Ok(Some(ClientboundEventEnum::Play(
                    ClientboundPlayEvent::Disconnect(packet.reason),
                ))),
                PlayClientboundPackets::DisguisedChat(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::DisguisedChat())))
                }
                PlayClientboundPackets::EntityEvent(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::EntityEvent())))
                }
                PlayClientboundPackets::EntityPositionSync(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::EntityPosition(
                        packet.entity_id,
                        packet.data,
                        packet.on_ground,
                    ))))
                }
                PlayClientboundPackets::Explode(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::Explode())))
                }
                PlayClientboundPackets::ForgetLevelChunk(packet) => Ok(Some(
                    ClientboundEventEnum::Play(ClientboundPlayEvent::ForgetChunk(packet.0)),
                )),
                PlayClientboundPackets::GameEvent(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::GameEvent())))
                }
                PlayClientboundPackets::GameRuleValues(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::GameRule())))
                }
                PlayClientboundPackets::GameTestHighlightPos(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::GameTestHighlight())))
                }
                PlayClientboundPackets::MountScreenOpen(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::MountScreen())))
                }
                PlayClientboundPackets::HurtAnimation(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::HurtAnimation())))
                }
                PlayClientboundPackets::InitializeBorder(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::InitializeBorder())))
                }
                PlayClientboundPackets::KeepAlive(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::KeepAlive(packet.id))))
                }
                PlayClientboundPackets::LevelChunkWithLight(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ChunkWithLight(
                        ChunkPos::new_xz(packet.chunk_x, packet.chunk_z),
                        packet.chunk_data,
                        packet.light_data,
                    ))))
                }
                PlayClientboundPackets::LevelEvent(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::LevelEvent())))
                }
                PlayClientboundPackets::LevelParticles(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::LevelParticles())))
                }
                PlayClientboundPackets::LightUpdate(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::LightUpdate(
                        ChunkPos::new_xz(packet.chunk_x, packet.chunk_z),
                        packet.light_data,
                    ))))
                }
                PlayClientboundPackets::Login(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::Login(packet.0))))
                }
                PlayClientboundPackets::LowDiskSpaceWarning(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::DiskSpaceWarning())))
                }
                PlayClientboundPackets::MapItemData(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::MapItemData())))
                }
                PlayClientboundPackets::MerchantOffers(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::MerchantOffers())))
                }
                PlayClientboundPackets::MoveEntityPos(packet) => Ok(Some(
                    ClientboundEventEnum::Play(ClientboundPlayEvent::MoveEntityPos(packet.into())),
                )),
                PlayClientboundPackets::MoveEntityPosRot(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::MoveEntityPosRot(
                        packet.into(),
                    ))))
                }
                PlayClientboundPackets::MoveMinecartAlongTrack(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::MoveMinecartTrack())))
                }
                PlayClientboundPackets::MoveEntityRot(packet) => Ok(Some(
                    ClientboundEventEnum::Play(ClientboundPlayEvent::MoveEntityRot(packet.into())),
                )),
                PlayClientboundPackets::MoveVehicle(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::MoveVehicle())))
                }
                PlayClientboundPackets::OpenBook(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::OpenBook())))
                }
                PlayClientboundPackets::OpenScreen(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::OpenScreen())))
                }
                PlayClientboundPackets::OpenSignEditor(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::OpenSignEditor())))
                }
                PlayClientboundPackets::Ping(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::Ping(packet.id))))
                }
                PlayClientboundPackets::PongResponse(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::Pong(packet.id))))
                }
                PlayClientboundPackets::PlaceGhostRecipe(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::GhostRecipe())))
                }
                PlayClientboundPackets::PlayerAbilities(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::PlayerAbilities())))
                }
                PlayClientboundPackets::PlayerChat(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::PlayerChat())))
                }
                PlayClientboundPackets::PlayerCombatEnd(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::PlayerCombatEnd())))
                }
                PlayClientboundPackets::PlayerCombatEnter(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::PlayerCombatEnter())))
                }
                PlayClientboundPackets::PlayerCombatKill(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::PlayerCombatKill())))
                }
                PlayClientboundPackets::PlayerInfoRemove(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::PlayerInfoRemove())))
                }
                PlayClientboundPackets::PlayerInfoUpdate(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::PlayerInfoUpdate())))
                }
                PlayClientboundPackets::PlayerLookAt(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::PlayerLookAt())))
                }
                PlayClientboundPackets::PlayerPosition(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::PlayerPosition(
                        packet.teleport_id,
                        packet.data,
                        packet.relative,
                    ))))
                }
                PlayClientboundPackets::PlayerRotation(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::PlayerRotation())))
                }
                PlayClientboundPackets::RecipeBookAdd(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::RecipeBookAdd())))
                }
                PlayClientboundPackets::RecipeBookRemove(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::RecipeBookRemove())))
                }
                PlayClientboundPackets::RecipeBookSettings(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::RecipeBookSettings())))
                }
                PlayClientboundPackets::RemoveEntities(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::RemoveEntities(
                        packet.entities,
                    ))))
                }
                PlayClientboundPackets::RemoveMobEffect(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::RemoveMobEffect())))
                }
                PlayClientboundPackets::ResetScore(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ResetScore())))
                }
                PlayClientboundPackets::ResourcePackPop(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ResourcePackPop())))
                }
                PlayClientboundPackets::ResourcePackPush(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ResourcePackPush())))
                }
                PlayClientboundPackets::Respawn(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::Respawn())))
                }
                PlayClientboundPackets::RotateHead(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::RotateHead())))
                }
                PlayClientboundPackets::SectionBlocksUpdate(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ChunkSectionUpdate())))
                }
                PlayClientboundPackets::SelectAdvancementsTab(_packet) => Ok(Some(
                    ClientboundEventEnum::Play(ClientboundPlayEvent::SelectAdvancementTab()),
                )),
                PlayClientboundPackets::ServerData(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ServerData())))
                }
                PlayClientboundPackets::SetActionBarText(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ActionBarText())))
                }
                PlayClientboundPackets::SetBorderCenter(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetBorderCenter())))
                }
                PlayClientboundPackets::SetBorderLerpSize(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetBorderLerpSize())))
                }
                PlayClientboundPackets::SetBorderSize(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetBorderSize())))
                }
                PlayClientboundPackets::SetBorderWarningDelay(_packet) => Ok(Some(
                    ClientboundEventEnum::Play(ClientboundPlayEvent::SetBorderWarningDelay()),
                )),
                PlayClientboundPackets::SetBorderWarningDistance(_packet) => Ok(Some(
                    ClientboundEventEnum::Play(ClientboundPlayEvent::SetBorderWarningDistance()),
                )),
                PlayClientboundPackets::SetCamera(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetCamera())))
                }
                PlayClientboundPackets::SetChunkCacheCenter(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ChunkCacheCenter())))
                }
                PlayClientboundPackets::SetChunkCacheRadius(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ChunkCacheRadius())))
                }
                PlayClientboundPackets::SetCursorItem(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetCursorItem())))
                }
                PlayClientboundPackets::SetDefaultSpawnPosition(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetDefaultSpawn())))
                }
                PlayClientboundPackets::SetDisplayObjective(_packet) => Ok(Some(
                    ClientboundEventEnum::Play(ClientboundPlayEvent::SetDisplayObjective()),
                )),
                PlayClientboundPackets::SetEntityData(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetEntityData(
                        SetEntityBundle::new::<Self>(packet.entity_id, packet.metadata),
                    ))))
                }
                PlayClientboundPackets::SetEntityLink(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetEntityLink())))
                }
                PlayClientboundPackets::SetEntityMotion(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetEntityMotion(
                        packet.entity_id,
                        packet.delta,
                    ))))
                }
                PlayClientboundPackets::SetEquipment(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetEquipment())))
                }
                PlayClientboundPackets::SetExperience(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetExperience())))
                }
                PlayClientboundPackets::SetHealth(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetHealth())))
                }
                PlayClientboundPackets::SetHeldSlot(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetHeldSlot())))
                }
                PlayClientboundPackets::SetObjective(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetObjective())))
                }
                PlayClientboundPackets::SetPassengers(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetPassengers())))
                }
                PlayClientboundPackets::SetPlayerInventory(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetPlayerInventory())))
                }
                PlayClientboundPackets::SetPlayerTeam(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetPlayerTeam())))
                }
                PlayClientboundPackets::SetScore(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetScore())))
                }
                PlayClientboundPackets::SetSimulationDistance(_packet) => Ok(Some(
                    ClientboundEventEnum::Play(ClientboundPlayEvent::SetSimulationDistance()),
                )),
                PlayClientboundPackets::SetSubtitleText(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetSubtitleText())))
                }
                PlayClientboundPackets::SetTime(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetTime())))
                }
                PlayClientboundPackets::SetTitleText(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetTitleText())))
                }
                PlayClientboundPackets::SetTitlesAnimation(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SetTitleAnimation())))
                }
                PlayClientboundPackets::SoundEntity(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SoundEntity())))
                }
                PlayClientboundPackets::Sound(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::Sound())))
                }
                PlayClientboundPackets::StartConfiguration(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::StartConfiguration)))
                }
                PlayClientboundPackets::StopSound(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::StopSound())))
                }
                PlayClientboundPackets::StoreCookie(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::StoreCookie())))
                }
                PlayClientboundPackets::SystemChat(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::SystemChat())))
                }
                PlayClientboundPackets::TabList(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::TabList())))
                }
                PlayClientboundPackets::TagQuery(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::TagQuery())))
                }
                PlayClientboundPackets::TakeItemEntity(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::TakeItemEntity())))
                }
                PlayClientboundPackets::TeleportEntity(packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::TeleportEntity(
                        packet.entity_id,
                        packet.data,
                        packet.relative,
                        packet.on_ground,
                    ))))
                }
                PlayClientboundPackets::TestInstanceBlockStatus(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::TestBlockStatus())))
                }
                PlayClientboundPackets::TickingState(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::TickingState())))
                }
                PlayClientboundPackets::TickingStep(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::TickingStep())))
                }
                PlayClientboundPackets::Transfer(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::Transfer())))
                }
                PlayClientboundPackets::UpdateAdvancements(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::UpdateAdvancements())))
                }
                PlayClientboundPackets::UpdateAttributes(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::UpdateAttributes())))
                }
                PlayClientboundPackets::UpdateMobEffect(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::UpdateMobEffect())))
                }
                PlayClientboundPackets::UpdateRecipes(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::UpdateRecipes())))
                }
                PlayClientboundPackets::UpdateTags(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::UpdateTags())))
                }
                PlayClientboundPackets::ProjectilePower(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ProjectilePower())))
                }
                PlayClientboundPackets::CustomReportDetails(_packet) => Ok(Some(
                    ClientboundEventEnum::Play(ClientboundPlayEvent::CustomReportDetails()),
                )),
                PlayClientboundPackets::ServerLinks(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ServerLinks())))
                }
                PlayClientboundPackets::Waypoint(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::Waypoint())))
                }
                PlayClientboundPackets::ClearDialog(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ClearDialog)))
                }
                PlayClientboundPackets::ShowDialog(_packet) => {
                    Ok(Some(ClientboundEventEnum::Play(ClientboundPlayEvent::ShowDialog())))
                }
            },
        }
    }

    fn server_event_to_packet(
        event: ServerboundEventEnum,
    ) -> Result<Option<VersionPacket<Self, Serverbound>>, ConnectionError> {
        match event {
            ServerboundEventEnum::Handshake(handshake) => {
                let ServerboundHandshakeEvent::Handshake(event) = handshake;
                let packet = IntentionC2SPacket::new(event);
                Ok(Some(VersionPacket::Handshake(HandshakeServerboundPackets::Intention(packet))))
            }

            ServerboundEventEnum::Status(_status) => {
                todo!()
            }

            ServerboundEventEnum::Login(login) => match login {
                ServerboundLoginEvent::AcknowledgeLogin => Ok(Some(VersionPacket::Login(
                    LoginServerboundPackets::LoginAcknowledged(LoginAcknowledgedC2SPacket),
                ))),
                ServerboundLoginEvent::CookieResponse(cookie, payload) => {
                    let packet = LoginCookieResponseC2SPacket { cookie, payload };
                    Ok(Some(VersionPacket::Login(LoginServerboundPackets::CookieResponse(packet))))
                }
                ServerboundLoginEvent::CustomPayload(query_id, payload) => {
                    let packet = CustomQueryAnswerC2SPacket { query_id, payload };
                    Ok(Some(VersionPacket::Login(LoginServerboundPackets::CustomQueryAnswer(
                        packet,
                    ))))
                }
                ServerboundLoginEvent::EncryptionResponse() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Login(LoginServerboundPackets::Key(packet))))
                }
                ServerboundLoginEvent::Hello(event) => {
                    let packet = HelloC2SPacket::new(event);
                    Ok(Some(VersionPacket::Login(LoginServerboundPackets::Hello(packet))))
                }
            },

            ServerboundEventEnum::Config(config) => match config {
                ServerboundConfigEvent::ClientInformation(information) => {
                    let packet = ClientInformationC2SPacket { information };
                    Ok(Some(VersionPacket::Config(ConfigServerboundPackets::ClientInformation(
                        packet,
                    ))))
                }
                ServerboundConfigEvent::KeepAlive(id) => {
                    let packet = KeepAliveC2SPacket { id };
                    Ok(Some(VersionPacket::Config(ConfigServerboundPackets::KeepAlive(packet))))
                }
                ServerboundConfigEvent::Pong(id) => {
                    let packet = ConfigPongC2SPacket { id };
                    Ok(Some(VersionPacket::Config(ConfigServerboundPackets::Pong(packet))))
                }
                ServerboundConfigEvent::ResourcePackResponse(selected) => {
                    let packet = SelectKnownPacksC2SPacket { selected };
                    Ok(Some(VersionPacket::Config(ConfigServerboundPackets::SelectKnownPacks(
                        packet,
                    ))))
                }
                ServerboundConfigEvent::ResourcePackUpdate() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(ConfigServerboundPackets::ResourcePack(packet))))
                }
                ServerboundConfigEvent::AcceptCodeOfConduct => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(ConfigServerboundPackets::AcceptCodeOfConduct(
                        packet,
                    ))))
                }
                ServerboundConfigEvent::CustomPayload(identifier, buffer) => {
                    let packet = ConfigCustomPayloadC2SPacket { identifier, buffer };
                    Ok(Some(VersionPacket::Config(ConfigServerboundPackets::CustomPayload(packet))))
                }
                ServerboundConfigEvent::CookieResponse(cookie, payload) => {
                    let packet = ConfigCookieResponseC2SPacket { cookie, payload };
                    Ok(Some(VersionPacket::Config(ConfigServerboundPackets::CookieResponse(
                        packet,
                    ))))
                }
                ServerboundConfigEvent::DialogAction() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Config(ConfigServerboundPackets::CustomClickAction(
                        packet,
                    ))))
                }
                ServerboundConfigEvent::AcknowledgeConfig => Ok(Some(VersionPacket::Config(
                    ConfigServerboundPackets::FinishConfiguration(FinishConfigurationC2SPacket),
                ))),
            },

            ServerboundEventEnum::Play(play) => match play {
                ServerboundPlayEvent::AcceptTeleportation(teleport_id) => {
                    let packet = AcceptTeleportationC2SPacket { teleport_id };
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::AcceptTeleportation(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::AcknowledgeConfiguration => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ClientCommand(packet))))
                }
                ServerboundPlayEvent::AdvancementSeen() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SeenAdvancements(packet))))
                }
                ServerboundPlayEvent::Attack() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::Attack(packet))))
                }
                ServerboundPlayEvent::BlockEntityTagQuery() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::BlockEntityTagQuery(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::BundleItemSelect() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::BundleItemSelected(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::ChangeDifficulty() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ChangeDifficulty(packet))))
                }
                ServerboundPlayEvent::ChangeGameMode() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ChangeGameMode(packet))))
                }
                ServerboundPlayEvent::ChatAcknowledge() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ChatAck(packet))))
                }
                ServerboundPlayEvent::ChatCommand() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ChatCommand(packet))))
                }
                ServerboundPlayEvent::ChatCommandSigned() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ChatCommandSigned(packet))))
                }
                ServerboundPlayEvent::ChatCommandSuggestion() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::CommandSuggestion(packet))))
                }
                ServerboundPlayEvent::ChatMessage() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::Chat(packet))))
                }
                ServerboundPlayEvent::ChatSessionUpdate() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ChatSessionUpdate(packet))))
                }
                ServerboundPlayEvent::ChunkBatchReceived(rate) => {
                    let packet = ChunkBatchReceivedC2SPacket { rate };
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ChunkBatchReceived(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::ClientCommand() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ClientCommand(packet))))
                }
                ServerboundPlayEvent::ClientInformation() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ClientInformation(packet))))
                }
                ServerboundPlayEvent::ClientTickEnd() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ClientTickEnd(packet))))
                }
                ServerboundPlayEvent::ContainerButtonClick() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ContainerButtonClick(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::ContainerClick() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ContainerClick(packet))))
                }
                ServerboundPlayEvent::ContainerClose() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ContainerClose(packet))))
                }
                ServerboundPlayEvent::ContainerSlotState() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(
                        PlayServerboundPackets::ContainerSlotStateChanged(packet),
                    )))
                }
                ServerboundPlayEvent::CookieResponse() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::CookieResponse(packet))))
                }
                ServerboundPlayEvent::CustomClickAction() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::CustomClickAction(packet))))
                }
                ServerboundPlayEvent::CustomPayload() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::CustomPayload(packet))))
                }
                ServerboundPlayEvent::DebugSubscription() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::DebugSubscriptionRequest(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::EditBoot() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::EditBook(packet))))
                }
                ServerboundPlayEvent::EntityTagQuery() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::EntityTagQuery(packet))))
                }
                ServerboundPlayEvent::Interact() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::Interact(packet))))
                }
                ServerboundPlayEvent::ItemRename() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::RenameItem(packet))))
                }
                ServerboundPlayEvent::JigsawGenerate() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::JigsawGenerate(packet))))
                }
                ServerboundPlayEvent::KeepAlive(id) => {
                    let packet = PlayKeepAliveC2SPacket { id };
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::KeepAlive(packet))))
                }
                ServerboundPlayEvent::LockDifficulty() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::LockDifficulty(packet))))
                }
                ServerboundPlayEvent::MoveBoat() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::PaddleBoat(packet))))
                }
                ServerboundPlayEvent::MovePlayerPos() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::MovePlayerPos(packet))))
                }
                ServerboundPlayEvent::MovePlayerPosRot() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::MovePlayerPosRot(packet))))
                }
                ServerboundPlayEvent::MovePlayerRot() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::MovePlayerRot(packet))))
                }
                ServerboundPlayEvent::MovePlayerStatus() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::MovePlayerStatusOnly(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::MoveVehicle() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::MoveVehicle(packet))))
                }
                ServerboundPlayEvent::PickItemFromBlock() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::PickItemFromBlock(packet))))
                }
                ServerboundPlayEvent::PickItemFromEntity() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::PickItemFromEntity(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::PingRequest(id) => {
                    let packet = PlayPingRequestC2SPacket { id };
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::PingRequest(packet))))
                }
                ServerboundPlayEvent::PlaceRecipe() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::PlaceRecipe(packet))))
                }
                ServerboundPlayEvent::PlayerAbilities() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::PlayerAbilities(packet))))
                }
                ServerboundPlayEvent::PlayerAction() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::PlayerAction(packet))))
                }
                ServerboundPlayEvent::PlayerCommand() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::PlayerCommand(packet))))
                }
                ServerboundPlayEvent::PlayerInput() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::PlayerInput(packet))))
                }
                ServerboundPlayEvent::PlayerLoaded() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::PlayerLoaded(packet))))
                }
                ServerboundPlayEvent::Pong(id) => {
                    let packet = PlayPongC2SPacket { id };
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::Pong(packet))))
                }
                ServerboundPlayEvent::RecipeBookSeen() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::RecipeBookSeenRecipe(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::RecipeBookSettings() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::RecipeBookChangeSettings(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::ResourcePack() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::ResourcePack(packet))))
                }
                ServerboundPlayEvent::SelectTrade() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SelectTrade(packet))))
                }
                ServerboundPlayEvent::SetBeaconEffect() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SetBeacon(packet))))
                }
                ServerboundPlayEvent::SetCarriedItem() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SetCarriedItem(packet))))
                }
                ServerboundPlayEvent::SetCommandBlock() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SetCommandBlock(packet))))
                }
                ServerboundPlayEvent::SetCommandMinecart() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SetCommandMinecart(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::SetCreativeSlot() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SetCreativeModeSlot(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::SetGameRule() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SetGameRule(packet))))
                }
                ServerboundPlayEvent::SetJigsawBlock() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SetJigsawBlock(packet))))
                }
                ServerboundPlayEvent::SetStructureBlock() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SetStructureBlock(packet))))
                }
                ServerboundPlayEvent::SetTestBlock() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SetTestBlock(packet))))
                }
                ServerboundPlayEvent::SignUpdate() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SignUpdate(packet))))
                }
                ServerboundPlayEvent::SpectateEntity() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::SpectateEntity(packet))))
                }
                ServerboundPlayEvent::SwingArm() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::Swing(packet))))
                }
                ServerboundPlayEvent::TeleportToEntity() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::TeleportToEntity(packet))))
                }
                ServerboundPlayEvent::TestBlockAction() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::TestInstanceBlockAction(
                        packet,
                    ))))
                }
                ServerboundPlayEvent::UseItem() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::UseItem(packet))))
                }
                ServerboundPlayEvent::UseItemOn() => {
                    let packet = todo!();
                    Ok(Some(VersionPacket::Play(PlayServerboundPackets::UseItemOn(packet))))
                }
            },
        }
    }

    fn server_packet_to_event(
        packet: VersionPacket<Self, Serverbound>,
    ) -> Result<Option<ServerboundEventEnum>, ConnectionError> {
        match packet {
            VersionPacket::Handshake(handshake) => match handshake {
                HandshakeServerboundPackets::Intention(packet) => Ok(Some(
                    ServerboundEventEnum::Handshake(ServerboundHandshakeEvent::Handshake(packet.0)),
                )),
            },

            VersionPacket::Status(_) => todo!(),

            VersionPacket::Login(login) => match login {
                LoginServerboundPackets::Hello(packet) => {
                    Ok(Some(ServerboundEventEnum::Login(ServerboundLoginEvent::Hello(packet.0))))
                }
                LoginServerboundPackets::Key(_packet) => Ok(Some(ServerboundEventEnum::Login(
                    ServerboundLoginEvent::EncryptionResponse(),
                ))),
                LoginServerboundPackets::CustomQueryAnswer(packet) => {
                    Ok(Some(ServerboundEventEnum::Login(ServerboundLoginEvent::CustomPayload(
                        packet.query_id,
                        packet.payload,
                    ))))
                }
                LoginServerboundPackets::LoginAcknowledged(_) => {
                    Ok(Some(ServerboundEventEnum::Login(ServerboundLoginEvent::AcknowledgeLogin)))
                }
                LoginServerboundPackets::CookieResponse(packet) => {
                    Ok(Some(ServerboundEventEnum::Login(ServerboundLoginEvent::CookieResponse(
                        packet.cookie,
                        packet.payload,
                    ))))
                }
            },

            VersionPacket::Config(config) => {
                match config {
                    ConfigServerboundPackets::ClientInformation(packet) => {
                        Ok(Some(ServerboundEventEnum::Config(
                            ServerboundConfigEvent::ClientInformation(packet.information),
                        )))
                    }
                    ConfigServerboundPackets::CookieResponse(packet) => {
                        Ok(Some(ServerboundEventEnum::Config(
                            ServerboundConfigEvent::CookieResponse(packet.cookie, packet.payload),
                        )))
                    }
                    ConfigServerboundPackets::CustomPayload(packet) => {
                        Ok(Some(ServerboundEventEnum::Config(
                            ServerboundConfigEvent::CustomPayload(packet.identifier, packet.buffer),
                        )))
                    }
                    ConfigServerboundPackets::FinishConfiguration(_) => Ok(Some(
                        ServerboundEventEnum::Config(ServerboundConfigEvent::AcknowledgeConfig),
                    )),
                    ConfigServerboundPackets::KeepAlive(packet) => Ok(Some(
                        ServerboundEventEnum::Config(ServerboundConfigEvent::KeepAlive(packet.id)),
                    )),
                    ConfigServerboundPackets::Pong(packet) => Ok(Some(
                        ServerboundEventEnum::Config(ServerboundConfigEvent::Pong(packet.id)),
                    )),
                    ConfigServerboundPackets::ResourcePack(_packet) => Ok(Some(
                        ServerboundEventEnum::Config(ServerboundConfigEvent::ResourcePackUpdate()),
                    )),
                    ConfigServerboundPackets::SelectKnownPacks(packet) => {
                        Ok(Some(ServerboundEventEnum::Config(
                            ServerboundConfigEvent::ResourcePackResponse(packet.selected),
                        )))
                    }
                    ConfigServerboundPackets::CustomClickAction(_packet) => Ok(Some(
                        ServerboundEventEnum::Config(ServerboundConfigEvent::DialogAction()),
                    )),
                    ConfigServerboundPackets::AcceptCodeOfConduct(_) => Ok(Some(
                        ServerboundEventEnum::Config(ServerboundConfigEvent::AcceptCodeOfConduct),
                    )),
                }
            }

            VersionPacket::Play(play) => match play {
                PlayServerboundPackets::AcceptTeleportation(packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::AcceptTeleportation(
                        packet.teleport_id,
                    ))))
                }
                PlayServerboundPackets::Attack(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::Attack())))
                }
                PlayServerboundPackets::BlockEntityTagQuery(_packet) => Ok(Some(
                    ServerboundEventEnum::Play(ServerboundPlayEvent::BlockEntityTagQuery()),
                )),
                PlayServerboundPackets::BundleItemSelected(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::BundleItemSelect())))
                }
                PlayServerboundPackets::ChangeDifficulty(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ChangeDifficulty())))
                }
                PlayServerboundPackets::ChangeGameMode(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ChangeGameMode())))
                }
                PlayServerboundPackets::ChatAck(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ChatAcknowledge())))
                }
                PlayServerboundPackets::ChatCommand(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ChatCommand())))
                }
                PlayServerboundPackets::ChatCommandSigned(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ChatCommandSigned())))
                }
                PlayServerboundPackets::Chat(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ChatMessage())))
                }
                PlayServerboundPackets::ChatSessionUpdate(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ChatSessionUpdate())))
                }
                PlayServerboundPackets::ChunkBatchReceived(packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ChunkBatchReceived(
                        packet.rate,
                    ))))
                }
                PlayServerboundPackets::ClientCommand(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ClientCommand())))
                }
                PlayServerboundPackets::ClientTickEnd(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ClientTickEnd())))
                }
                PlayServerboundPackets::ClientInformation(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ClientInformation())))
                }
                PlayServerboundPackets::CommandSuggestion(_packet) => Ok(Some(
                    ServerboundEventEnum::Play(ServerboundPlayEvent::ChatCommandSuggestion()),
                )),
                PlayServerboundPackets::ConfigurationAcknowledged(_) => Ok(Some(
                    ServerboundEventEnum::Play(ServerboundPlayEvent::AcknowledgeConfiguration),
                )),
                PlayServerboundPackets::ContainerButtonClick(_packet) => Ok(Some(
                    ServerboundEventEnum::Play(ServerboundPlayEvent::ContainerButtonClick()),
                )),
                PlayServerboundPackets::ContainerClick(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ContainerClick())))
                }
                PlayServerboundPackets::ContainerClose(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ContainerClose())))
                }
                PlayServerboundPackets::ContainerSlotStateChanged(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ContainerSlotState())))
                }
                PlayServerboundPackets::CookieResponse(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::CookieResponse())))
                }
                PlayServerboundPackets::CustomPayload(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::CustomPayload())))
                }
                PlayServerboundPackets::DebugSubscriptionRequest(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::DebugSubscription())))
                }
                PlayServerboundPackets::EditBook(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::EditBoot())))
                }
                PlayServerboundPackets::EntityTagQuery(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::EntityTagQuery())))
                }
                PlayServerboundPackets::Interact(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::Interact())))
                }
                PlayServerboundPackets::JigsawGenerate(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::JigsawGenerate())))
                }
                PlayServerboundPackets::KeepAlive(packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::KeepAlive(packet.id))))
                }
                PlayServerboundPackets::LockDifficulty(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::LockDifficulty())))
                }
                PlayServerboundPackets::MovePlayerPos(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::MovePlayerPos())))
                }
                PlayServerboundPackets::MovePlayerPosRot(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::MovePlayerPosRot())))
                }
                PlayServerboundPackets::MovePlayerRot(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::MovePlayerRot())))
                }
                PlayServerboundPackets::MovePlayerStatusOnly(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::MovePlayerStatus())))
                }
                PlayServerboundPackets::MoveVehicle(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::MoveVehicle())))
                }
                PlayServerboundPackets::PaddleBoat(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::MoveBoat())))
                }
                PlayServerboundPackets::PickItemFromBlock(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::PickItemFromBlock())))
                }
                PlayServerboundPackets::PickItemFromEntity(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::PickItemFromEntity())))
                }
                PlayServerboundPackets::PingRequest(packet) => Ok(Some(
                    ServerboundEventEnum::Play(ServerboundPlayEvent::PingRequest(packet.id)),
                )),
                PlayServerboundPackets::PlaceRecipe(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::PlaceRecipe())))
                }
                PlayServerboundPackets::PlayerAbilities(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::PlayerAbilities())))
                }
                PlayServerboundPackets::PlayerAction(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::PlayerAction())))
                }
                PlayServerboundPackets::PlayerCommand(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::PlayerCommand())))
                }
                PlayServerboundPackets::PlayerInput(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::PlayerInput())))
                }
                PlayServerboundPackets::PlayerLoaded(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::PlayerLoaded())))
                }
                PlayServerboundPackets::Pong(packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::Pong(packet.id))))
                }
                PlayServerboundPackets::RecipeBookChangeSettings(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::RecipeBookSettings())))
                }
                PlayServerboundPackets::RecipeBookSeenRecipe(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::RecipeBookSeen())))
                }
                PlayServerboundPackets::RenameItem(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ItemRename())))
                }
                PlayServerboundPackets::ResourcePack(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::ResourcePack())))
                }
                PlayServerboundPackets::SeenAdvancements(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::AdvancementSeen())))
                }
                PlayServerboundPackets::SelectTrade(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SelectTrade())))
                }
                PlayServerboundPackets::SetBeacon(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SetBeaconEffect())))
                }
                PlayServerboundPackets::SetCarriedItem(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SetCarriedItem())))
                }
                PlayServerboundPackets::SetCommandBlock(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SetCommandBlock())))
                }
                PlayServerboundPackets::SetCommandMinecart(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SetCommandMinecart())))
                }
                PlayServerboundPackets::SetCreativeModeSlot(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SetCreativeSlot())))
                }
                PlayServerboundPackets::SetGameRule(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SetGameRule())))
                }
                PlayServerboundPackets::SetJigsawBlock(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SetJigsawBlock())))
                }
                PlayServerboundPackets::SetStructureBlock(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SetStructureBlock())))
                }
                PlayServerboundPackets::SetTestBlock(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SetTestBlock())))
                }
                PlayServerboundPackets::SignUpdate(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SignUpdate())))
                }
                PlayServerboundPackets::SpectateEntity(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SpectateEntity())))
                }
                PlayServerboundPackets::Swing(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::SwingArm())))
                }
                PlayServerboundPackets::TeleportToEntity(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::TeleportToEntity())))
                }
                PlayServerboundPackets::TestInstanceBlockAction(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::TestBlockAction())))
                }
                PlayServerboundPackets::UseItemOn(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::UseItemOn())))
                }
                PlayServerboundPackets::UseItem(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::UseItem())))
                }
                PlayServerboundPackets::CustomClickAction(_packet) => {
                    Ok(Some(ServerboundEventEnum::Play(ServerboundPlayEvent::CustomClickAction())))
                }
            },
        }
    }
}
