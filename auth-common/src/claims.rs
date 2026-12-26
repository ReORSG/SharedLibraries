use super::*;

// Separate structs make missing, duplicate and incorrectly typed fields decode errors.
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct AccessClaims {
    iss: String,
    aud: String,
    sub: String,
    player_id: u64,
    sid: String,
    iat: u64,
    exp: u64,
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct DiscordClaims {
    iss: String,
    aud: String,
    sub: String,
    jti: String,
    iat: u64,
    exp: u64,
}

fn expires_at(now: u64) -> Result<u64, Error> {
    // exp (Unix seconds) = iat + 300 seconds.
    now.checked_add(LIFETIME_SECONDS)
        .ok_or(Error::InvalidClaims)
}

fn validate_time(iat: u64, exp: u64, now: u64) -> Result<(), Error> {
    // iat <= now < exp implies 0 < exp - iat. Check ordering before subtraction.
    if iat > now || now >= exp || exp - iat > LIFETIME_SECONDS {
        return Err(Error::InvalidClaims);
    }
    Ok(())
}

fn subject(value: &str) -> Result<u64, Error> {
    let id = value.parse::<u64>().map_err(|_| Error::InvalidClaims)?;
    if value != id.to_string() {
        return Err(Error::InvalidClaims);
    }
    Ok(id)
}

impl AccessClaims {
    pub(super) fn issue(issuer: &str, id: AccessIdentity, now: u64) -> Result<Self, Error> {
        if id.session_id.is_nil() {
            return Err(Error::InvalidClaims);
        }
        Ok(Self {
            iss: issuer.into(),
            aud: ACCESS_AUDIENCE.into(),
            sub: id.account_id.get().to_string(),
            player_id: id.player_id.get(),
            sid: id.session_id.to_string(),
            iat: now,
            exp: expires_at(now)?,
        })
    }

    pub(super) fn identity(self, player: PlayerId, now: u64) -> Result<AccessIdentity, Error> {
        validate_time(self.iat, self.exp, now)?;
        let session_id = Uuid::parse_str(&self.sid).map_err(|_| Error::InvalidClaims)?;
        if session_id.is_nil() || player.get() != self.player_id {
            return Err(Error::InvalidClaims);
        }
        Ok(AccessIdentity {
            account_id: AccountId::try_from(subject(&self.sub)?)
                .map_err(|_| Error::InvalidClaims)?,
            player_id: player,
            session_id,
        })
    }
}

impl DiscordClaims {
    pub(super) fn issue(issuer: &str, id: DiscordIdentity, now: u64) -> Result<Self, Error> {
        if id.token_id.is_nil() {
            return Err(Error::InvalidClaims);
        }
        Ok(Self {
            iss: issuer.into(),
            aud: DISCORD_AUDIENCE.into(),
            sub: id.user_id.get().to_string(),
            jti: id.token_id.to_string(),
            iat: now,
            exp: expires_at(now)?,
        })
    }

    pub(super) fn identity(self, now: u64) -> Result<DiscordIdentity, Error> {
        validate_time(self.iat, self.exp, now)?;
        let token_id = Uuid::parse_str(&self.jti).map_err(|_| Error::InvalidClaims)?;
        if token_id.is_nil() || token_id.to_string() != self.jti {
            return Err(Error::InvalidClaims);
        }
        Ok(DiscordIdentity {
            user_id: DiscordUserId::try_from(subject(&self.sub)?)
                .map_err(|_| Error::InvalidClaims)?,
            token_id,
        })
    }
}
