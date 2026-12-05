use serde::{Deserialize, Serialize, de::DeserializeOwned};
use crate::store::{self, AccountProfile};
use url::Url;
use uuid::Uuid;

#[derive(Clone)]
pub struct SocialClient {
    base_url: String,
    token: Option<String>,
    http: reqwest::Client,
}

impl std::fmt::Debug for SocialClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SocialClient")
            .field("base_url", &self.base_url)
            .field("token", &self.token.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialUser {
    pub id: String,
    pub username: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialPresence {
    pub status: String,
    pub activity: Option<String>,
    pub game_version: Option<String>,
    pub instance_label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialFriend {
    pub user: SocialUser,
    pub presence: Option<SocialPresence>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialFriendRequest {
    pub id: String,
    pub from: SocialUser,
    pub to: SocialUser,
    pub created_at: i64,
    pub incoming: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialInvite {
    pub id: String,
    pub from: SocialUser,
    pub to: SocialUser,
    pub game_version: String,
    pub instance_label: String,
    pub state: String,
    pub created_at: i64,
    pub expires_at: i64,
    pub incoming: bool,
}

#[derive(Debug, Clone)]
pub struct SocialDashboard {
    pub me: SocialUser,
    pub friends: Vec<SocialFriend>,
    pub requests: Vec<SocialFriendRequest>,
    pub invites: Vec<SocialInvite>,
}

#[derive(Debug, Deserialize)]
struct AuthResponse {
    user: SocialUser,
    access_token: String,
    expires_at: i64,
}

#[derive(Debug, Deserialize)]
struct ErrorResponse {
    error: Option<String>,
}

#[derive(Debug, Serialize)]
struct Credentials<'a> {
    username: &'a str,
    password: &'a str,
    display_name: Option<&'a str>,
}

#[derive(Debug, Serialize)]
struct FriendRequestBody<'a> {
    username: &'a str,
}

#[derive(Debug, Serialize)]
struct PresenceBody<'a> {
    status: &'a str,
    activity: Option<&'a str>,
    game_version: Option<&'a str>,
    instance_label: Option<&'a str>,
    visibility: &'a str,
}

#[derive(Debug, Serialize)]
struct InviteBody<'a> {
    friend_id: &'a str,
    game_version: &'a str,
    instance_label: &'a str,
}

impl SocialClient {
    /// Connects the currently selected Minecraft profile without presenting a separate
    /// Social registration/login flow. A random service credential is created once and
    /// kept in the OS credential store, scoped to this launcher profile and server.
    pub async fn connect_profile(
        server_url: &str,
        profile: &AccountProfile,
    ) -> Result<(Self, SocialUser), String> {
        let server = normalize_server_url(server_url)?;
        if let Some((username, password)) = store::load_social_credentials(&server, &profile.id)? {
            return Self::login(&server, &username, &password).await;
        }

        let username = format!("g{}", &Uuid::new_v4().simple().to_string()[..15]);
        let password = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
        let (client, user) = Self::register(&server, &username, &profile.name, &password).await?;
        store::store_social_credentials(&server, &profile.id, &username, &password)?;
        Ok((client, user))
    }

    pub fn new(server_url: &str, token: Option<String>) -> Result<Self, String> {
        let normalized = normalize_server_url(server_url)?;
        let http = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(8))
            .timeout(std::time::Duration::from_secs(20))
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(concat!("GlowstoneCL/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|error| format!("Не удалось создать HTTP-клиент Glowstone Social: {error}"))?;
        Ok(Self {
            base_url: normalized,
            token,
            http,
        })
    }

    pub fn server_url(&self) -> &str {
        &self.base_url
    }

    pub fn session_token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    fn endpoint(&self, path: &str) -> Result<Url, String> {
        Url::parse(&self.base_url)
            .and_then(|base| base.join(path.trim_start_matches('/')))
            .map_err(|error| format!("Некорректный адрес Glowstone Social: {error}"))
    }

    fn request(&self, method: reqwest::Method, path: &str) -> Result<reqwest::RequestBuilder, String> {
        let url = self.endpoint(path)?;
        let builder = self.http.request(method, url);
        Ok(if let Some(token) = self.token.as_deref() {
            builder.bearer_auth(token)
        } else {
            builder
        })
    }

    async fn decode<T: DeserializeOwned>(&self, request: reqwest::RequestBuilder) -> Result<T, String> {
        let response = request.send().await
            .map_err(|error| format!("Не удалось связаться с Glowstone Social: {error}"))?;
        let status = response.status();
        let body = response.text().await
            .map_err(|error| format!("Не удалось прочитать ответ Glowstone Social: {error}"))?;
        if !status.is_success() {
            let message = serde_json::from_str::<ErrorResponse>(&body)
                .ok()
                .and_then(|error| error.error)
                .unwrap_or_else(|| format!("Сервер вернул HTTP {status}."));
            return Err(message);
        }
        serde_json::from_str(&body)
            .map_err(|error| format!("Сервер Glowstone Social вернул некорректный ответ: {error}"))
    }

    async fn decode_empty(&self, request: reqwest::RequestBuilder) -> Result<(), String> {
        let response = request.send().await
            .map_err(|error| format!("Не удалось связаться с Glowstone Social: {error}"))?;
        let status = response.status();
        if status.is_success() {
            Ok(())
        } else {
            let body = response.text().await.unwrap_or_default();
            let message = serde_json::from_str::<ErrorResponse>(&body)
                .ok()
                .and_then(|error| error.error)
                .unwrap_or_else(|| format!("Сервер вернул HTTP {status}."));
            Err(message)
        }
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        self.decode(self.request(reqwest::Method::GET, path)?).await
    }

    async fn post<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: &B) -> Result<T, String> {
        self.decode(self.request(reqwest::Method::POST, path)?.json(body)).await
    }

    async fn post_empty<B: Serialize>(&self, path: &str, body: &B) -> Result<(), String> {
        self.decode_empty(self.request(reqwest::Method::POST, path)?.json(body)).await
    }

    async fn post_no_body(&self, path: &str) -> Result<(), String> {
        self.decode_empty(self.request(reqwest::Method::POST, path)?).await
    }

    async fn delete(&self, path: &str) -> Result<(), String> {
        self.decode_empty(self.request(reqwest::Method::DELETE, path)?).await
    }

    async fn authenticate(
        server_url: &str,
        path: &str,
        username: &str,
        password: &str,
        display_name: Option<&str>,
    ) -> Result<(Self, SocialUser), String> {
        let mut client = Self::new(server_url, None)?;
        let body = Credentials { username, password, display_name };
        let response: AuthResponse = client.post(path, &body).await?;
        if response.expires_at <= unix_time() {
            return Err("Сервер выдал уже истёкшую Glowstone Social сессию.".to_owned());
        }
        client.token = Some(response.access_token);
        Ok((client, response.user))
    }

    pub async fn register(
        server_url: &str,
        username: &str,
        display_name: &str,
        password: &str,
    ) -> Result<(Self, SocialUser), String> {
        Self::authenticate(server_url, "v1/auth/register", username, password, Some(display_name)).await
    }

    pub async fn login(
        server_url: &str,
        username: &str,
        password: &str,
    ) -> Result<(Self, SocialUser), String> {
        Self::authenticate(server_url, "v1/auth/login", username, password, None).await
    }

    pub async fn restore(server_url: &str, token: String) -> Result<(Self, SocialUser), String> {
        let client = Self::new(server_url, Some(token))?;
        let user = client.get("v1/me").await?;
        Ok((client, user))
    }

    pub async fn logout(&self) -> Result<(), String> {
        self.post_no_body("v1/auth/logout").await
    }

    pub async fn dashboard(&self) -> Result<SocialDashboard, String> {
        let (me, friends, requests, invites): (
            SocialUser,
            Vec<SocialFriend>,
            Vec<SocialFriendRequest>,
            Vec<SocialInvite>,
        ) = tokio::try_join!(
            self.get("v1/me"),
            self.get("v1/friends"),
            self.get("v1/friends/requests"),
            self.get("v1/invites"),
        )?;
        Ok(SocialDashboard { me, friends, requests, invites })
    }

    pub async fn search_users(&self, query: &str) -> Result<Vec<SocialUser>, String> {
        let mut url = self.endpoint("v1/users/search")?;
        url.query_pairs_mut().append_pair("q", query);
        let mut request = self.http.get(url);
        if let Some(token) = self.token.as_deref() {
            request = request.bearer_auth(token);
        }
        self.decode(request).await
    }

    pub async fn send_friend_request(&self, username: &str) -> Result<SocialFriendRequest, String> {
        self.post("v1/friends/requests", &FriendRequestBody { username }).await
    }

    pub async fn accept_friend_request(&self, request_id: &str) -> Result<(), String> {
        self.post_no_body(&format!("v1/friends/requests/{request_id}/accept")).await
    }

    pub async fn reject_friend_request(&self, request_id: &str) -> Result<(), String> {
        self.post_no_body(&format!("v1/friends/requests/{request_id}/reject")).await
    }

    pub async fn remove_friend(&self, friend_id: &str) -> Result<(), String> {
        self.delete(&format!("v1/friends/{friend_id}")).await
    }

    pub async fn block_user(&self, user_id: &str) -> Result<(), String> {
        self.post_no_body(&format!("v1/blocks/{user_id}")).await
    }

    pub async fn unblock_user(&self, user_id: &str) -> Result<(), String> {
        self.delete(&format!("v1/blocks/{user_id}")).await
    }

    pub async fn set_presence(
        &self,
        status: &str,
        activity: Option<&str>,
        game_version: Option<&str>,
        instance_label: Option<&str>,
        visibility: &str,
    ) -> Result<(), String> {
        let body = PresenceBody { status, activity, game_version, instance_label, visibility };
        self.post_empty("v1/presence", &body).await
    }

    pub async fn heartbeat(&self) -> Result<(), String> {
        self.post_no_body("v1/presence/heartbeat").await
    }

    pub async fn send_invite(
        &self,
        friend_id: &str,
        game_version: &str,
        instance_label: &str,
    ) -> Result<SocialInvite, String> {
        self.post("v1/invites", &InviteBody { friend_id, game_version, instance_label }).await
    }

    pub async fn accept_invite(&self, invite_id: &str) -> Result<(), String> {
        self.post_no_body(&format!("v1/invites/{invite_id}/accept")).await
    }

    pub async fn decline_invite(&self, invite_id: &str) -> Result<(), String> {
        self.post_no_body(&format!("v1/invites/{invite_id}/decline")).await
    }

    pub async fn revoke_invite(&self, invite_id: &str) -> Result<(), String> {
        self.delete(&format!("v1/invites/{invite_id}")).await
    }
}

fn normalize_server_url(input: &str) -> Result<String, String> {
    let candidate = input.trim();
    if candidate.is_empty() {
        return Err("Укажи адрес сервера Glowstone Social.".to_owned());
    }
    let with_scheme = if candidate.contains("://") {
        candidate.to_owned()
    } else {
        format!("https://{candidate}")
    };
    let mut url = Url::parse(&with_scheme)
        .map_err(|error| format!("Некорректный адрес сервера: {error}"))?;
    if !matches!(url.scheme(), "https" | "http") {
        return Err("Glowstone Social поддерживает только HTTPS (HTTP — лишь для localhost).".to_owned());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("Не помещай логин и пароль внутрь адреса сервера.".to_owned());
    }
    let local_host = url.host_str().is_some_and(|host| {
        let host = host.trim_start_matches('[').trim_end_matches(']');
        host.eq_ignore_ascii_case("localhost")
            || host.parse::<std::net::IpAddr>().is_ok_and(|address| address.is_loopback())
    });
    if url.scheme() != "https" && !local_host {
        return Err("Для удалённого сервера обязательно HTTPS. HTTP разрешён только для localhost/loopback.".to_owned());
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err("Адрес сервера не должен содержать query-параметры или fragment.".to_owned());
    }
    let path = format!("{}/", url.path().trim_end_matches('/'));
    url.set_path(&path);
    Ok(url.to_string())
}

fn unix_time() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secure_remote_server_requires_https() {
        assert!(normalize_server_url("social.example.net").is_ok());
        assert!(normalize_server_url("https://social.example.net/").is_ok());
        assert!(normalize_server_url("http://social.example.net").is_err());
    }

    #[test]
    fn plain_http_is_allowed_for_loopback_development() {
        assert!(normalize_server_url("http://localhost:8080").is_ok());
        assert!(normalize_server_url("http://127.0.0.1:8080").is_ok());
        assert!(normalize_server_url("http://[::1]:8080").is_ok());
    }

    #[test]
    fn rejects_credentials_and_non_http_schemes() {
        assert!(normalize_server_url("ftp://social.example.net").is_err());
        assert!(normalize_server_url("https://user:pass@example.net").is_err());
        assert!(normalize_server_url("https://example.net/?token=secret").is_err());
    }
}
