use super::*;
use serde_json::json;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn key() -> Result<SigningKey, Error> {
    // Generate ephemeral fixtures so no private material is stored in the repository.
    let mut seed = [0u8; ed25519_dalek::SECRET_KEY_LENGTH];
    getrandom::fill(&mut seed).map_err(|_| Error::InvalidConfiguration)?;
    Ok(SigningKey::from_bytes(&seed))
}

fn issuer(name: &str, key: &SigningKey) -> Issuer {
    Issuer {
        name: name.into(),
        key: key.verifying_key(),
    }
}

#[test]
fn access_checks_time_player_and_signature() -> TestResult {
    let secret = key()?;
    let signer = Signer::new("api".into(), &secret)?;
    let verifier = Verifier::new(issuer("api", &secret), None)?;
    let identity = AccessIdentity {
        account_id: AccountId::try_from(1)?,
        player_id: PlayerId::try_from(2)?,
        session_id: Uuid::from_u128(3),
    };
    let token = signer.access(identity, 100)?;
    assert!(verifier.access(&token, identity.player_id, 100)? == identity);
    assert!(verifier.access(&token, identity.player_id, 399)? == identity);
    assert!(verifier.access(&token, identity.player_id, 99).is_err());
    assert!(verifier.access(&token, identity.player_id, 400).is_err());
    assert!(
        verifier
            .access(&token, PlayerId::try_from(3)?, 100)
            .is_err()
    );
    let other = Verifier::new(issuer("api", &key()?), None)?;
    assert!(other.access(&token, identity.player_id, 100).is_err());
    assert!(signer.access(identity, u64::MAX).is_err());
    assert!(
        signer
            .access(
                AccessIdentity {
                    session_id: Uuid::nil(),
                    ..identity
                },
                100
            )
            .is_err()
    );
    Ok(())
}

#[test]
fn discord_requires_a_separate_key_and_canonical_uuid() -> TestResult {
    let api = key()?;
    let bot = key()?;
    assert!(Verifier::new(issuer("api", &api), Some(issuer("bot", &api))).is_err());
    let verifier = Verifier::new(issuer("api", &api), Some(issuer("bot", &bot)))?;
    let signer = Signer::new("bot".into(), &bot)?;
    let identity = DiscordIdentity {
        user_id: DiscordUserId::try_from(u64::MAX)?,
        token_id: Uuid::from_u128(99),
    };
    let token = signer.discord(identity, 10)?;
    assert!(verifier.discord(&token, 10)? == identity);
    assert!(verifier.discord(&token, 310).is_err());
    assert!(verifier.access(&token, PlayerId::try_from(1)?, 10).is_err());
    let simple = signer.sign(&json!({
        "iss": "bot", "aud": DISCORD_AUDIENCE, "sub": "1",
        "jti": identity.token_id.simple().to_string(), "iat": 10, "exp": 11,
    }))?;
    assert!(verifier.discord(&simple, 10).is_err());
    Ok(())
}

#[test]
fn invalid_signed_claims_do_not_create_contexts() -> TestResult {
    let secret = key()?;
    let signer = Signer::new("api".into(), &secret)?;
    let verifier = Verifier::new(issuer("api", &secret), None)?;
    let player = PlayerId::try_from(1)?;
    let valid = json!({
        "iss": "api", "aud": ACCESS_AUDIENCE, "sub": "2", "player_id": 1,
        "sid": Uuid::from_u128(42).to_string(), "iat": 100, "exp": 101,
    });
    assert!(verifier.access(&signer.sign(&valid)?, player, 100).is_ok());
    for (name, value) in [
        ("iss", json!("other")),
        ("aud", json!(DISCORD_AUDIENCE)),
        ("sub", json!("02")),
        ("sub", json!("0")),
        ("sub", json!(u64::MAX.to_string())),
        ("sid", json!(Uuid::nil().to_string())),
        ("iat", json!(-1)),
        ("iat", json!("100")),
        ("exp", json!(100)),
        ("exp", json!(401)),
        ("exp", json!(99)),
        ("exp", json!(101.5)),
    ] {
        let mut data = valid.clone();
        data[name] = value;
        assert!(
            verifier.access(&signer.sign(&data)?, player, 100).is_err(),
            "{name}"
        );
    }
    assert!(
        verifier
            .access(&"a".repeat(MAX_TOKEN_BYTES + 1), player, 100)
            .is_err()
    );
    Ok(())
}

#[test]
fn required_claims_must_be_present_once() {
    let duplicate = r#"{"iss":"a","aud":"b","sub":"1","sub":"2","jti":"id","iat":1,"exp":2}"#;
    let missing = r#"{"iss":"a","aud":"b","sub":"1","iat":1,"exp":2}"#;
    assert!(serde_json::from_str::<DiscordClaims>(duplicate).is_err());
    assert!(serde_json::from_str::<DiscordClaims>(missing).is_err());
    assert!(serde_json::from_str::<AccessClaims>(missing).is_err());
}
