use std::net::IpAddr;
use std::time::Duration;

use chrono::{DateTime, Utc};
use reqwest::{Client, Url};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::data::{AccountKind, MinecraftAccount};
use crate::error::{AuthError, AuthResult};

const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Deserialize)]
struct Session {
    token: String,
    expires: DateTime<Utc>,
    account: Profile,
}

#[derive(Deserialize)]
struct Profile {
    id: Uuid,
    username: String,
    email: String,
}

impl From<Session> for MinecraftAccount {
    fn from(session: Session) -> Self {
        Self {
            id: session.account.id,
            username: session.account.username,
            email: Some(session.account.email),
            access_token: session.token,
            expires: session.expires,
            kind: AccountKind::Server,
            signed_out: false,
        }
    }
}

#[derive(Deserialize)]
struct Renamed {
    account: Profile,
}

#[derive(Deserialize)]
struct Rejection {
    code: String,
    error: String,
}

/// Passwords cross this connection, so plain http is only accepted inside the local network
fn endpoint(base: &str, path: &str) -> AuthResult<Url> {
    let invalid = || AuthError::InvalidServer(base.to_string());
    let url = Url::parse(&format!("{}/api/{path}", base.trim().trim_end_matches('/')))
        .map_err(|_| invalid())?;
    let host = url.host_str().ok_or_else(invalid)?;
    let local = host == "localhost"
        || host
            .trim_matches(['[', ']'])
            .parse::<IpAddr>()
            .is_ok_and(|ip| match ip {
                IpAddr::V4(ip) => ip.is_loopback() || ip.is_private(),
                IpAddr::V6(ip) => ip.is_loopback() || ip.is_unique_local(),
            });
    match url.scheme() {
        "https" => Ok(url),
        "http" if local => Ok(url),
        _ => Err(invalid()),
    }
}

async fn post<T: DeserializeOwned>(
    http: &Client,
    base: &str,
    path: &str,
    token: Option<&str>,
    body: &Value,
) -> AuthResult<T> {
    let mut request = http.post(endpoint(base, path)?).timeout(TIMEOUT).json(body);
    if let Some(token) = token {
        request = request.bearer_auth(token);
    }
    let response = request
        .send()
        .await
        .map_err(|err| AuthError::Unreachable(err.without_url()))?;
    let status = response.status();
    let bytes = response
        .bytes()
        .await
        .map_err(|err| AuthError::Unreachable(err.without_url()))?;
    if status.is_success() {
        return serde_json::from_slice(&bytes).map_err(|_| AuthError::BadReply(status.as_u16()));
    }
    Err(match serde_json::from_slice::<Rejection>(&bytes) {
        Ok(Rejection { code, error }) => AuthError::Rejected {
            code,
            message: error,
        },
        Err(_) => AuthError::BadReply(status.as_u16()),
    })
}

/// Mails a one-time code, the account exists once [`confirm`] sends that code back
pub async fn register(http: &Client, base: &str, email: &str, password: &str) -> AuthResult<()> {
    let body = json!({ "email": email, "password": password });
    post::<Value>(http, base, "register", None, &body).await?;
    Ok(())
}

pub async fn confirm(
    http: &Client,
    base: &str,
    email: &str,
    password: &str,
    code: &str,
) -> AuthResult<MinecraftAccount> {
    let body = json!({ "email": email, "password": password, "code": code });
    Ok(post::<Session>(http, base, "confirm", None, &body)
        .await?
        .into())
}

/// Changes the in-game name, and with it the player id made from that name
pub async fn rename(
    http: &Client,
    base: &str,
    account: MinecraftAccount,
    username: &str,
) -> AuthResult<MinecraftAccount> {
    let body = json!({ "username": username });
    let renamed: Renamed = post(http, base, "name", Some(&account.access_token), &body).await?;
    Ok(MinecraftAccount {
        id: renamed.account.id,
        username: renamed.account.username,
        ..account
    })
}

pub async fn login(
    http: &Client,
    base: &str,
    email: &str,
    password: &str,
) -> AuthResult<MinecraftAccount> {
    let body = json!({ "email": email, "password": password });
    Ok(post::<Session>(http, base, "login", None, &body)
        .await?
        .into())
}

/// Tells the server this player is about to join from here, which its Minecraft plugin checks
pub async fn announce_play(http: &Client, base: &str, token: &str) -> AuthResult<()> {
    post::<Value>(http, base, "play", Some(token), &json!({})).await?;
    Ok(())
}

pub async fn logout(http: &Client, base: &str, token: &str) -> AuthResult<()> {
    post::<Value>(http, base, "logout", Some(token), &json!({})).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::endpoint;

    #[test]
    fn plain_http_stays_on_the_local_network() {
        for ok in [
            "https://hesap.example.com/",
            "http://localhost:8090",
            "http://127.0.0.1:8090",
            "http://192.168.1.20:8090",
            "http://[::1]:8090",
        ] {
            assert!(endpoint(ok, "login").is_ok(), "{ok}");
        }
        for bad in [
            "http://hesap.example.com",
            "http://8.8.8.8",
            "http://localhost.evil.com",
            "ftp://127.0.0.1",
            "hesap.example.com",
            "",
        ] {
            assert!(endpoint(bad, "login").is_err(), "{bad}");
        }
        assert_eq!(
            endpoint("https://a.b/ ", "login").unwrap().as_str(),
            "https://a.b/api/login"
        );
    }
}
