use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    // These are snapshots of the four wire schemas in Specifications/design/system.
    println!("cargo:rerun-if-changed=proto");
    let inputs = [
        "proto/public_api.proto",
        #[cfg(feature = "master")]
        "proto/game_types.proto",
        #[cfg(feature = "master")]
        "proto/master_data.proto",
        #[cfg(feature = "replay")]
        "proto/guild_battle_replay.proto",
    ];
    prost_build::Config::new()
        .protoc_executable(protoc_bin_vendored::protoc_bin_path()?)
        .compile_protos(&inputs, &["proto"])?;
    Ok(())
}
