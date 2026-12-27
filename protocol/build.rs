use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    // These are snapshots of the wire schemas in Specifications/design/system.
    println!("cargo:rerun-if-changed=proto");
    let inputs = [
        "proto/public_api.proto",
        #[cfg(feature = "master")]
        "proto/game_types.proto",
        #[cfg(feature = "master")]
        "proto/master_data.proto",
        #[cfg(feature = "replay")]
        "proto/guild_battle_replay.proto",
        #[cfg(feature = "private-api")]
        "proto/private_api.proto",
        #[cfg(feature = "notifications")]
        "proto/discord_notifications.proto",
    ];
    let mut config = prost_build::Config::new();
    config.protoc_executable(protoc_bin_vendored::protoc_bin_path()?);
    let descriptors = config.load_fds(&inputs, &["proto"])?;
    #[cfg(feature = "client-json")]
    {
        const PACKAGE: &str = "game.publicapi";
        config.type_attribute(
            format!(".{PACKAGE}"),
            "#[derive(serde::Serialize, serde::Deserialize)]",
        );
        config.message_attribute(
            format!(".{PACKAGE}"),
            "#[serde(default, deny_unknown_fields)]",
        );
        let public = descriptors
            .file
            .iter()
            .find(|file| file.package() == PACKAGE)
            .ok_or("missing public API descriptor")?;
        for message in &public.message_type {
            for field in &message.field {
                // The JavaScript boundary carries every uint64 as a decimal string.
                if field.r#type().as_str_name() == "TYPE_UINT64" {
                    let adapter = if field.proto3_optional() {
                        "optional_uint64"
                    } else {
                        "uint64"
                    };
                    config.field_attribute(
                        format!(".{PACKAGE}.{}.{}", message.name(), field.name()),
                        format!("#[serde(with = \"crate::client_json::{adapter}\")]"),
                    );
                }
            }
        }
    }
    config.compile_fds(descriptors)?;
    Ok(())
}
