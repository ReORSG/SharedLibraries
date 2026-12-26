//! Session JWTs. The caller supplies the current Unix second and loads the keys.
#![forbid(unsafe_code)]

use common_types::{AccountId, DiscordUserId, PlayerId};
use ed25519_dalek::{SigningKey, VerifyingKey, pkcs8::EncodePrivateKey};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use uuid::Uuid;

mod claims;
use claims::{AccessClaims, DiscordClaims};

#[cfg(test)]
mod tests;

// design/server/session/02.md and 03.md. Match the Public API wire size limit.
pub const MAX_TOKEN_BYTES: usize = 8192;
pub const LIFETIME_SECONDS: u64 = 300;
const ACCESS_AUDIENCE: &str = "game-api";
const DISCORD_AUDIENCE: &str = "game-discord-authorization";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidConfiguration,
    InvalidClaims,
    InvalidToken,
    SigningFailed,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "JWT error: {self:?}")
    }
}

impl std::error::Error for Error {}

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct AccessIdentity {
    pub account_id: AccountId,
    pub player_id: PlayerId,
    pub session_id: Uuid,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct DiscordIdentity {
    pub user_id: DiscordUserId,
    pub token_id: Uuid,
}

pub struct Signer {
    issuer: String,
    key: EncodingKey,
}

impl Signer {
    pub fn new(issuer: String, key: &SigningKey) -> Result<Self, Error> {
        if issuer.is_empty() {
            return Err(Error::InvalidConfiguration);
        }
        let der = key
            .to_pkcs8_der()
            .map_err(|_| Error::InvalidConfiguration)?;
        Ok(Self {
            issuer,
            key: EncodingKey::from_ed_der(der.as_bytes()),
        })
    }

    pub fn access(&self, identity: AccessIdentity, now: u64) -> Result<String, Error> {
        self.sign(&AccessClaims::issue(&self.issuer, identity, now)?)
    }

    pub fn discord(&self, identity: DiscordIdentity, now: u64) -> Result<String, Error> {
        self.sign(&DiscordClaims::issue(&self.issuer, identity, now)?)
    }

    fn sign(&self, claims: &impl Serialize) -> Result<String, Error> {
        let token = encode(&Header::new(Algorithm::EdDSA), claims, &self.key)
            .map_err(|_| Error::SigningFailed)?;
        if token.len() > MAX_TOKEN_BYTES {
            return Err(Error::InvalidConfiguration);
        }
        Ok(token)
    }
}

pub struct Issuer {
    pub name: String,
    pub key: VerifyingKey,
}

struct Validator {
    key: DecodingKey,
    policy: Validation,
}

impl Validator {
    fn new(issuer: Issuer, audience: &str) -> Result<Self, Error> {
        if issuer.name.is_empty() || issuer.key.is_weak() {
            return Err(Error::InvalidConfiguration);
        }
        let mut policy = Validation::new(Algorithm::EdDSA);
        policy.set_issuer(&[issuer.name]);
        policy.set_audience(&[audience]);
        policy.set_required_spec_claims(&["iss", "aud", "sub", "exp"]);
        // The typed claims below enforce exp and iat together against the caller's clock.
        policy.validate_exp = false;
        policy.leeway = 0;
        Ok(Self {
            key: DecodingKey::from_ed_der(issuer.key.as_bytes()),
            policy,
        })
    }

    fn verify<T: DeserializeOwned + Clone>(&self, token: &str) -> Result<T, Error> {
        if token.len() > MAX_TOKEN_BYTES {
            return Err(Error::InvalidToken);
        }
        decode::<T>(token, &self.key, &self.policy)
            .map(|data| data.claims)
            .map_err(|_| Error::InvalidToken)
    }
}

/// Select a verifier by request purpose, never by a token header or unverified claim.
pub struct Verifier {
    access: Validator,
    discord: Option<Validator>,
}

impl Verifier {
    pub fn new(access: Issuer, discord: Option<Issuer>) -> Result<Self, Error> {
        if discord
            .as_ref()
            .is_some_and(|other| other.key == access.key)
        {
            return Err(Error::InvalidConfiguration);
        }
        Ok(Self {
            access: Validator::new(access, ACCESS_AUDIENCE)?,
            discord: discord
                .map(|i| Validator::new(i, DISCORD_AUDIENCE))
                .transpose()?,
        })
    }

    pub fn access(&self, token: &str, player: PlayerId, now: u64) -> Result<AccessIdentity, Error> {
        self.access
            .verify::<AccessClaims>(token)?
            .identity(player, now)
    }

    pub fn discord(&self, token: &str, now: u64) -> Result<DiscordIdentity, Error> {
        let validator = self.discord.as_ref().ok_or(Error::InvalidConfiguration)?;
        validator.verify::<DiscordClaims>(token)?.identity(now)
    }
}
