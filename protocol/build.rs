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
    prost_build::Config::new()
        .protoc_executable(protoc_bin_vendored::protoc_bin_path()?)
        .compile_protos(&inputs, &["proto"])?;
    Ok(())
}
