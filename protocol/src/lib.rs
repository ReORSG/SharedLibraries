//! Generated wire types only. Disable default features for a public API only client.
#![forbid(unsafe_code)]

#[cfg(feature = "client-json")]
mod client_json;

pub mod public_api {
    include!(concat!(env!("OUT_DIR"), "/game.publicapi.rs"));
}

#[cfg(feature = "master")]
pub mod model {
    include!(concat!(env!("OUT_DIR"), "/game.model.rs"));
}

#[cfg(feature = "replay")]
pub mod replay {
    include!(concat!(env!("OUT_DIR"), "/game.guildbattle.replay.rs"));
}

#[cfg(feature = "notifications")]
pub mod notifications {
    include!(concat!(env!("OUT_DIR"), "/game.notifications.rs"));
}

// prost resolves imported types relative to their original package names.
#[cfg(feature = "private-api")]
use public_api as publicapi;
#[cfg(feature = "private-api")]
mod guildbattle {
    pub use crate::replay;
}

#[cfg(feature = "private-api")]
pub mod private_api {
    include!(concat!(env!("OUT_DIR"), "/game.privateapi.rs"));
}

#[cfg(test)]
mod tests {
    use prost::Message;

    #[cfg(feature = "notifications")]
    #[test]
    fn operations_event_preserves_the_battle_id() -> Result<(), prost::DecodeError> {
        use super::notifications::{NotifyOperationsRequest, OperationsEvent};
        let bytes = b"\x08\x04\x10\x2a";
        let notification = NotifyOperationsRequest::decode(bytes.as_slice())?;
        assert_eq!(notification.event(), OperationsEvent::FinalResultFailed);
        assert_eq!(notification.guild_battle_id, 42);
        assert_eq!(notification.encode_to_vec(), bytes.as_slice());
        Ok(())
    }

    #[cfg(feature = "private-api")]
    #[test]
    fn assignment_includes_both_time_bounds() -> Result<(), prost::DecodeError> {
        use super::private_api::GetGuildBattleAssignmentResponse;
        let bytes = b"\x08\x01\x12\x01a\x18\x05\x20\x08";
        let message = GetGuildBattleAssignmentResponse::decode(bytes.as_slice())?;
        assert!(message.exists);
        assert_eq!(message.game_server_instance_id, "a");
        assert_eq!((message.start_at, message.end_at), (5, 8));
        Ok(())
    }

    #[test]
    fn public_login_declares_the_provider_at_field_six() -> Result<(), prost::DecodeError> {
        use super::public_api::LoginRequest;
        let bytes = b"\x32\x04NONE";
        let login = LoginRequest::decode(bytes.as_slice())?;
        assert_eq!(login.additional_authorization_provider, "NONE");
        assert_eq!(login.encode_to_vec(), bytes.as_slice());
        assert!(LoginRequest::decode(b"\x32\x04NO".as_slice()).is_err());
        Ok(())
    }

    #[cfg(feature = "master")]
    #[test]
    fn explicit_empty_skill_is_distinct_from_omission() -> Result<(), prost::DecodeError> {
        use super::model::{CharacterAttribute, CharacterMasterData};
        let character = CharacterMasterData::decode(b"\x10\x01\x58\x00".as_slice())?;
        assert_eq!(character.attribute(), CharacterAttribute::Pierce);
        assert_eq!(character.skill1_id, Some(0));
        assert_eq!(character.skill2_id, None);
        Ok(())
    }

    #[cfg(feature = "replay")]
    #[test]
    fn replay_has_a_delimited_envelope_and_payload() -> Result<(), prost::DecodeError> {
        use super::replay::{GuildBattleReplayEnvelope, guild_battle_replay_envelope::Payload};
        let bytes = b"\x04\x12\x00\x50\x01";
        let event = GuildBattleReplayEnvelope::decode_length_delimited(bytes.as_slice())?;
        assert_eq!(event.event_index, 1);
        assert!(matches!(event.payload, Some(Payload::Create(_))));
        assert!(
            GuildBattleReplayEnvelope::decode_length_delimited(b"\x04\x12".as_slice()).is_err()
        );
        Ok(())
    }
}
