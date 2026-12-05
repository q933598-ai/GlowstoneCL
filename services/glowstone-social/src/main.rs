use std::{
    env,
    net::SocketAddr,
    path::Path,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use ring::signature::{ED25519, UnparsedPublicKey};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path as RoutePath, Query, State},
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const SESSION_TTL_SECONDS: i64 = 30 * 24 * 60 * 60;
const CHALLENGE_TTL_SECONDS: i64 = 60;
const PRESENCE_TTL_SECONDS: i64 = 90;
const INVITE_TTL_SECONDS: i64 = 5 * 60;

#[derive(Clone)]
struct AppState {
    db: Arc<Mutex<Connection>>,
}

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self { status, message: message.into() }
    }

    fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, message)
    }

    fn unauthorized() -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "Нужен вход в Glowstone Social.")
    }

    fn forbidden(message: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, message)
    }

    fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, message)
    }

    fn conflict(message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, message)
    }

    fn internal() -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "Внутренняя ошибка Glowstone Social.")
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(ErrorBody { error: self.message })).into_response()
    }
}

type ApiResult<T> = Result<Json<T>, ApiError>;

#[derive(Debug, Clone, Serialize)]
struct PublicUser {
    id: String,
    username: String,
    display_name: String,
}

#[derive(Debug, Serialize)]
struct AuthResponse {
    user: PublicUser,
    access_token: String,
    expires_at: i64,
}

#[derive(Debug, Deserialize)]
struct ChallengeRequest {
    public_key: String,
}

#[derive(Debug, Serialize)]
struct ChallengeResponse {
    challenge: String,
    expires_at: i64,
}

#[derive(Debug, Deserialize)]
struct IdentifyRequest {
    public_key: String,
    challenge: String,
    signature: String,
    display_name: String,
}

#[derive(Debug, Deserialize)]
struct SearchQuery {
    q: String,
}

#[derive(Debug, Deserialize)]
struct FriendRequestBody {
    username: String,
}

#[derive(Debug, Serialize)]
struct FriendRequestView {
    id: String,
    from: PublicUser,
    to: PublicUser,
    created_at: i64,
    incoming: bool,
}

#[derive(Debug, Deserialize)]
struct PresenceUpdate {
    status: String,
    #[serde(default)]
    activity: Option<String>,
    #[serde(default)]
    game_version: Option<String>,
    #[serde(default)]
    instance_label: Option<String>,
    #[serde(default = "default_visibility")]
    visibility: String,
}

fn default_visibility() -> String { "friends".to_owned() }

#[derive(Debug, Clone, Serialize)]
struct PresenceView {
    status: String,
    activity: Option<String>,
    game_version: Option<String>,
    instance_label: Option<String>,
}

#[derive(Debug, Serialize)]
struct FriendView {
    user: PublicUser,
    presence: Option<PresenceView>,
}


#[derive(Debug, Deserialize)]
struct InviteRequest {
    friend_id: String,
    game_version: String,
    instance_label: String,
}

#[derive(Debug, Serialize)]
struct InviteView {
    id: String,
    from: PublicUser,
    to: PublicUser,
    game_version: String,
    instance_label: String,
    state: String,
    created_at: i64,
    expires_at: i64,
    incoming: bool,
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64
}

fn db(state: &AppState) -> Result<std::sync::MutexGuard<'_, Connection>, ApiError> {
    state.db.lock().map_err(|_| ApiError::internal())
}

fn db_error(error: rusqlite::Error) -> ApiError {
    tracing::error!("database operation failed: {error}");
    ApiError::internal()
}

fn display_name_valid(name: &str) -> bool {
    let count = name.chars().count();
    (1..=32).contains(&count) && !name.chars().any(char::is_control)
}

fn new_token() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

fn token_hash(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}

fn public_user(connection: &Connection, user_id: &str) -> Result<PublicUser, ApiError> {
    connection.query_row(
        "SELECT id, username, display_name FROM users WHERE id = ?1",
        [user_id],
        |row| Ok(PublicUser {
            id: row.get(0)?,
            username: row.get(1)?,
            display_name: row.get(2)?,
        }),
    ).optional().map_err(db_error)?
        .ok_or_else(|| ApiError::not_found("Пользователь не найден."))
}

fn current_user_id(state: &AppState, headers: &HeaderMap) -> Result<String, ApiError> {
    let header = headers.get(AUTHORIZATION).and_then(|value| value.to_str().ok())
        .ok_or_else(ApiError::unauthorized)?;
    let token = header.strip_prefix("Bearer ").filter(|value| !value.is_empty())
        .ok_or_else(ApiError::unauthorized)?;
    let hash = token_hash(token);
    let connection = db(state)?;
    let user_id = connection.query_row(
        "SELECT user_id FROM sessions WHERE token_hash = ?1 AND expires_at > ?2",
        params![hash, now()],
        |row| row.get::<_, String>(0),
    ).optional().map_err(db_error)?;
    user_id.ok_or_else(ApiError::unauthorized)
}

fn create_session(connection: &Connection, user_id: &str) -> Result<AuthResponse, ApiError> {
    let token = new_token();
    let expires_at = now() + SESSION_TTL_SECONDS;
    connection.execute(
        "INSERT INTO sessions(token_hash, user_id, expires_at, created_at) VALUES(?1, ?2, ?3, ?4)",
        params![token_hash(&token), user_id, expires_at, now()],
    ).map_err(db_error)?;
    Ok(AuthResponse {
        user: public_user(connection, user_id)?,
        access_token: token,
        expires_at,
    })
}

fn friendship_exists(connection: &Connection, a: &str, b: &str) -> Result<bool, ApiError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM friendships WHERE (user_low = ?1 AND user_high = ?2) OR (user_low = ?2 AND user_high = ?1))",
        params![a, b],
        |row| row.get(0),
    ).map_err(db_error)?)
}

fn blocked_either_way(connection: &Connection, a: &str, b: &str) -> Result<bool, ApiError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM blocks WHERE (blocker_id = ?1 AND blocked_id = ?2) OR (blocker_id = ?2 AND blocked_id = ?1))",
        params![a, b],
        |row| row.get(0),
    ).map_err(db_error)?)
}

async fn health() -> &'static str { "ok" }

fn decode_public_key(encoded: &str) -> Result<Vec<u8>, ApiError> {
    let bytes = BASE64.decode(encoded)
        .map_err(|_| ApiError::bad_request("Некорректный публичный ключ профиля."))?;
    if bytes.len() != 32 {
        return Err(ApiError::bad_request("Публичный ключ Ed25519 должен содержать 32 байта."));
    }
    Ok(bytes)
}

fn friend_code(public_key: &[u8]) -> String {
    let fingerprint = format!("{:x}", Sha256::digest(public_key));
    format!("g{}", &fingerprint[..15])
}

async fn auth_challenge(
    State(state): State<AppState>,
    Json(input): Json<ChallengeRequest>,
) -> ApiResult<ChallengeResponse> {
    let public_key = decode_public_key(&input.public_key)?;
    let public_key = BASE64.encode(public_key);
    let challenge = new_token();
    let expires_at = now() + CHALLENGE_TTL_SECONDS;
    let connection = db(&state)?;
    connection.execute(
        "DELETE FROM auth_challenges WHERE expires_at <= ?1",
        [now()],
    ).map_err(db_error)?;
    connection.execute(
        "INSERT OR REPLACE INTO auth_challenges(public_key, challenge, expires_at) VALUES(?1, ?2, ?3)",
        params![public_key, challenge, expires_at],
    ).map_err(db_error)?;
    Ok(Json(ChallengeResponse { challenge, expires_at }))
}

async fn identify(
    State(state): State<AppState>,
    Json(input): Json<IdentifyRequest>,
) -> ApiResult<AuthResponse> {
    if !display_name_valid(input.display_name.trim()) {
        return Err(ApiError::bad_request("Имя Minecraft-профиля должно содержать от 1 до 32 символов."));
    }
    if input.challenge.len() > 128 {
        return Err(ApiError::bad_request("Некорректный запрос авторизации."));
    }
    let public_key_bytes = decode_public_key(&input.public_key)?;
    let public_key = BASE64.encode(&public_key_bytes);
    let signature = BASE64.decode(&input.signature)
        .map_err(|_| ApiError::bad_request("Некорректная подпись профиля."))?;
    if signature.len() != 64 {
        return Err(ApiError::bad_request("Подпись Ed25519 должна содержать 64 байта."));
    }

    let connection = db(&state)?;
    let challenge_row: Option<(String, i64)> = connection.query_row(
        "SELECT challenge, expires_at FROM auth_challenges WHERE public_key = ?1",
        [&public_key],
        |row| Ok((row.get(0)?, row.get(1)?)),
    ).optional().map_err(db_error)?;
    let Some((expected_challenge, expires_at)) = challenge_row else {
        return Err(ApiError::unauthorized());
    };
    if expires_at <= now() || expected_challenge != input.challenge {
        return Err(ApiError::unauthorized());
    }
    UnparsedPublicKey::new(&ED25519, &public_key_bytes)
        .verify(input.challenge.as_bytes(), &signature)
        .map_err(|_| ApiError::unauthorized())?;

    connection.execute(
        "DELETE FROM auth_challenges WHERE public_key = ?1 AND challenge = ?2",
        params![public_key, input.challenge],
    ).map_err(db_error)?;

    let user_id: Option<String> = connection.query_row(
        "SELECT user_id FROM identity_keys WHERE public_key = ?1",
        [&public_key],
        |row| row.get(0),
    ).optional().map_err(db_error)?;
    let user_id = if let Some(user_id) = user_id {
        connection.execute(
            "UPDATE users SET display_name = ?1 WHERE id = ?2",
            params![input.display_name.trim(), user_id],
        ).map_err(db_error)?;
        user_id
    } else {
        let user_id = Uuid::new_v4().to_string();
        let code = friend_code(&public_key_bytes);
        // Password login is not part of this protocol. The legacy NOT NULL column
        // remains for databases created by earlier builds and stores only a marker.
        connection.execute(
            "INSERT INTO users(id, username, display_name, password_hash, created_at)
             VALUES(?1, ?2, ?3, 'key-auth-only', ?4)",
            params![user_id, code, input.display_name.trim(), now()],
        ).map_err(db_error)?;
        connection.execute(
            "INSERT INTO identity_keys(public_key, user_id, created_at) VALUES(?1, ?2, ?3)",
            params![public_key, user_id, now()],
        ).map_err(db_error)?;
        user_id
    };

    Ok(Json(create_session(&connection, &user_id)?))
}

async fn me(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<PublicUser> {
    let user_id = current_user_id(&state, &headers)?;
    let connection = db(&state)?;
    Ok(Json(public_user(&connection, &user_id)?))
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Result<StatusCode, ApiError> {
    let header = headers.get(AUTHORIZATION).and_then(|value| value.to_str().ok())
        .ok_or_else(ApiError::unauthorized)?;
    let token = header.strip_prefix("Bearer ").ok_or_else(ApiError::unauthorized)?;
    db(&state)?.execute("DELETE FROM sessions WHERE token_hash = ?1", [token_hash(token)]).map_err(db_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn search_users(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SearchQuery>,
) -> ApiResult<Vec<PublicUser>> {
    let user_id = current_user_id(&state, &headers)?;
    let term = query.q.trim().to_ascii_lowercase();
    if term.len() != 16
        || !term.starts_with('g')
        || !term[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(ApiError::bad_request("Введи полный 16-символьный код друга."));
    }
    let connection = db(&state)?;
    let mut statement = connection.prepare(
        "SELECT u.id, u.username, u.display_name
         FROM users u
         WHERE u.id != ?1 AND u.username = ?2
           AND NOT EXISTS (
             SELECT 1 FROM blocks b
             WHERE (b.blocker_id = ?1 AND b.blocked_id = u.id)
                OR (b.blocker_id = u.id AND b.blocked_id = ?1)
           )
         ORDER BY u.username LIMIT 20"
    ).map_err(db_error)?;
    let users = statement.query_map(params![user_id, term], |row| {
        Ok(PublicUser { id: row.get(0)?, username: row.get(1)?, display_name: row.get(2)? })
    }).map_err(db_error)?
      .collect::<Result<Vec<_>, _>>().map_err(db_error)?;
    Ok(Json(users))
}

async fn send_friend_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<FriendRequestBody>,
) -> ApiResult<FriendRequestView> {
    let user_id = current_user_id(&state, &headers)?;
    let connection = db(&state)?;
    let target = connection.query_row(
        "SELECT id FROM users WHERE username = ?1 COLLATE NOCASE",
        [input.username.trim()],
        |row| row.get::<_, String>(0),
    ).optional().map_err(db_error)?
        .ok_or_else(|| ApiError::not_found("Glowstone ID не найден."))?;
    if target == user_id { return Err(ApiError::bad_request("Нельзя добавить самого себя.")); }
    if blocked_either_way(&connection, &user_id, &target)? {
        return Err(ApiError::forbidden("Нельзя отправить заявку этому пользователю."));
    }
    if friendship_exists(&connection, &user_id, &target)? {
        return Err(ApiError::conflict("Вы уже друзья."));
    }
    let existing: Option<(String, String, i64)> = connection.query_row(
        "SELECT id, from_user_id, created_at FROM friend_requests
         WHERE (from_user_id = ?1 AND to_user_id = ?2) OR (from_user_id = ?2 AND to_user_id = ?1)",
        params![user_id, target],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ).optional().map_err(db_error)?;
    if let Some((id, from_user, created_at)) = existing {
        if from_user == target {
            let from = public_user(&connection, &from_user)?;
            let to = public_user(&connection, &user_id)?;
            return Ok(Json(FriendRequestView { id, from, to, created_at, incoming: true }));
        }
        return Err(ApiError::conflict("Заявка этому пользователю уже отправлена."));
    }
    let id = Uuid::new_v4().to_string();
    let created_at = now();
    connection.execute(
        "INSERT INTO friend_requests(id, from_user_id, to_user_id, created_at) VALUES(?1, ?2, ?3, ?4)",
        params![id, user_id, target, created_at],
    ).map_err(db_error)?;
    Ok(Json(FriendRequestView {
        id,
        from: public_user(&connection, &user_id)?,
        to: public_user(&connection, &target)?,
        created_at,
        incoming: false,
    }))
}

async fn list_friend_requests(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Vec<FriendRequestView>> {
    let user_id = current_user_id(&state, &headers)?;
    let connection = db(&state)?;
    let mut statement = connection.prepare(
        "SELECT id, from_user_id, to_user_id, created_at FROM friend_requests
         WHERE from_user_id = ?1 OR to_user_id = ?1 ORDER BY created_at DESC"
    ).map_err(db_error)?;
    let rows = statement.query_map([&user_id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i64>(3)?,
        ))
    }).map_err(db_error)?.collect::<Result<Vec<_>, _>>().map_err(db_error)?;
    let mut requests = Vec::with_capacity(rows.len());
    for (id, from_id, to_id, created_at) in rows {
        requests.push(FriendRequestView {
            id,
            from: public_user(&connection, &from_id)?,
            to: public_user(&connection, &to_id)?,
            created_at,
            incoming: to_id == user_id,
        });
    }
    Ok(Json(requests))
}

async fn accept_friend_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    RoutePath(request_id): RoutePath<String>,
) -> Result<StatusCode, ApiError> {
    let user_id = current_user_id(&state, &headers)?;
    let connection = db(&state)?;
    let from_id = connection.query_row(
        "SELECT from_user_id FROM friend_requests WHERE id = ?1 AND to_user_id = ?2",
        params![request_id, user_id],
        |row| row.get::<_, String>(0),
    ).optional().map_err(db_error)?
        .ok_or_else(|| ApiError::not_found("Входящая заявка не найдена."))?;
    if blocked_either_way(&connection, &user_id, &from_id)? {
        return Err(ApiError::forbidden("Заявка недоступна из-за блокировки."));
    }
    let (low, high) = ordered_pair(&user_id, &from_id);
    connection.execute(
        "INSERT OR IGNORE INTO friendships(user_low, user_high, created_at) VALUES(?1, ?2, ?3)",
        params![low, high, now()],
    ).map_err(db_error)?;
    connection.execute(
        "DELETE FROM friend_requests WHERE (from_user_id = ?1 AND to_user_id = ?2) OR (from_user_id = ?2 AND to_user_id = ?1)",
        params![user_id, from_id],
    ).map_err(db_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn reject_friend_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    RoutePath(request_id): RoutePath<String>,
) -> Result<StatusCode, ApiError> {
    let user_id = current_user_id(&state, &headers)?;
    let changed = db(&state)?.execute(
        "DELETE FROM friend_requests WHERE id = ?1 AND to_user_id = ?2",
        params![request_id, user_id],
    ).map_err(db_error)?;
    if changed == 0 { return Err(ApiError::not_found("Входящая заявка не найдена.")); }
    Ok(StatusCode::NO_CONTENT)
}

fn ordered_pair(a: &str, b: &str) -> (String, String) {
    if a <= b { (a.to_owned(), b.to_owned()) } else { (b.to_owned(), a.to_owned()) }
}

async fn list_friends(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Vec<FriendView>> {
    let user_id = current_user_id(&state, &headers)?;
    let connection = db(&state)?;
    let mut statement = connection.prepare(
        "SELECT CASE WHEN user_low = ?1 THEN user_high ELSE user_low END
         FROM friendships WHERE user_low = ?1 OR user_high = ?1 ORDER BY created_at DESC"
    ).map_err(db_error)?;
    let friend_ids = statement.query_map([&user_id], |row| row.get::<_, String>(0))
        .map_err(db_error)?.collect::<Result<Vec<_>, _>>().map_err(db_error)?;
    let mut friends = Vec::with_capacity(friend_ids.len());
    for friend_id in friend_ids {
        friends.push(FriendView {
            user: public_user(&connection, &friend_id)?,
            presence: read_presence(&connection, &friend_id)?,
        });
    }
    Ok(Json(friends))
}

fn read_presence(connection: &Connection, user_id: &str) -> Result<Option<PresenceView>, ApiError> {
    let stored = connection.query_row(
        "SELECT status, activity, game_version, instance_label, visibility, expires_at
         FROM presence WHERE user_id = ?1",
        [user_id],
        |row| Ok((
            row.get::<_, String>(0)?,
            row.get::<_, Option<String>>(1)?,
            row.get::<_, Option<String>>(2)?,
            row.get::<_, Option<String>>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, i64>(5)?,
        )),
    ).optional().map_err(db_error)?;
    let Some((status, activity, game_version, instance_label, visibility, expires_at)) = stored else {
        return Ok(None);
    };
    if expires_at <= now() || visibility == "nobody" || status == "invisible" {
        return Ok(None);
    }
    Ok(Some(PresenceView {
        status,
        activity,
        game_version,
        instance_label,
    }))
}

async fn remove_friend(
    State(state): State<AppState>,
    headers: HeaderMap,
    RoutePath(friend_id): RoutePath<String>,
) -> Result<StatusCode, ApiError> {
    let user_id = current_user_id(&state, &headers)?;
    let (low, high) = ordered_pair(&user_id, &friend_id);
    db(&state)?.execute(
        "DELETE FROM friendships WHERE user_low = ?1 AND user_high = ?2",
        params![low, high],
    ).map_err(db_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn block_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    RoutePath(target_id): RoutePath<String>,
) -> Result<StatusCode, ApiError> {
    let user_id = current_user_id(&state, &headers)?;
    if user_id == target_id { return Err(ApiError::bad_request("Нельзя заблокировать самого себя.")); }
    let connection = db(&state)?;
    let _ = public_user(&connection, &target_id)?;
    connection.execute(
        "INSERT OR IGNORE INTO blocks(blocker_id, blocked_id, created_at) VALUES(?1, ?2, ?3)",
        params![user_id, target_id, now()],
    ).map_err(db_error)?;
    let (low, high) = ordered_pair(&user_id, &target_id);
    connection.execute(
        "DELETE FROM friendships WHERE user_low = ?1 AND user_high = ?2",
        params![low, high],
    ).map_err(db_error)?;
    connection.execute(
        "DELETE FROM friend_requests WHERE (from_user_id = ?1 AND to_user_id = ?2) OR (from_user_id = ?2 AND to_user_id = ?1)",
        params![user_id, target_id],
    ).map_err(db_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn unblock_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    RoutePath(target_id): RoutePath<String>,
) -> Result<StatusCode, ApiError> {
    let user_id = current_user_id(&state, &headers)?;
    db(&state)?.execute(
        "DELETE FROM blocks WHERE blocker_id = ?1 AND blocked_id = ?2",
        params![user_id, target_id],
    ).map_err(db_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn set_presence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<PresenceUpdate>,
) -> Result<StatusCode, ApiError> {
    let user_id = current_user_id(&state, &headers)?;
    if !matches!(input.status.as_str(), "online" | "busy" | "invisible") {
        return Err(ApiError::bad_request("Неизвестный статус присутствия."));
    }
    if !matches!(input.visibility.as_str(), "friends" | "nobody") {
        return Err(ApiError::bad_request("Видимость должна быть friends или nobody."));
    }
    let activity = clean_optional(input.activity, 64);
    let game_version = clean_optional(input.game_version, 32);
    let instance_label = clean_optional(input.instance_label, 32);
    db(&state)?.execute(
        "INSERT INTO presence(user_id, status, activity, game_version, instance_label, visibility, updated_at, expires_at)
         VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(user_id) DO UPDATE SET status=excluded.status, activity=excluded.activity,
           game_version=excluded.game_version, instance_label=excluded.instance_label,
           visibility=excluded.visibility, updated_at=excluded.updated_at, expires_at=excluded.expires_at",
        params![user_id, input.status, activity, game_version, instance_label, input.visibility, now(), now() + PRESENCE_TTL_SECONDS],
    ).map_err(db_error)?;
    Ok(StatusCode::NO_CONTENT)
}

fn clean_optional(value: Option<String>, limit: usize) -> Option<String> {
    value.map(|item| item.trim().chars().filter(|ch| !ch.is_control()).take(limit).collect::<String>())
        .filter(|item| !item.is_empty())
}

async fn heartbeat(State(state): State<AppState>, headers: HeaderMap) -> Result<StatusCode, ApiError> {
    let user_id = current_user_id(&state, &headers)?;
    db(&state)?.execute(
        "UPDATE presence SET expires_at = ?1, updated_at = ?2 WHERE user_id = ?3",
        params![now() + PRESENCE_TTL_SECONDS, now(), user_id],
    ).map_err(db_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_invite(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<InviteRequest>,
) -> ApiResult<InviteView> {
    let user_id = current_user_id(&state, &headers)?;
    if input.friend_id == user_id { return Err(ApiError::bad_request("Нельзя пригласить самого себя.")); }
    let connection = db(&state)?;
    if !friendship_exists(&connection, &user_id, &input.friend_id)? {
        return Err(ApiError::forbidden("Приглашать можно только друзей."));
    }
    if input.game_version.trim().is_empty() || input.game_version.len() > 32
        || input.instance_label.trim().is_empty() || input.instance_label.len() > 32
    {
        return Err(ApiError::bad_request("Укажи название сборки и версию игры (до 32 символов)."));
    }
    let _ = public_user(&connection, &input.friend_id)?;
    let id = Uuid::new_v4().to_string();
    let created_at = now();
    let expires_at = created_at + INVITE_TTL_SECONDS;
    connection.execute(
        "INSERT INTO invites(id, from_user_id, to_user_id, game_version, instance_label, state, created_at, expires_at)
         VALUES(?1, ?2, ?3, ?4, ?5, 'pending', ?6, ?7)",
        params![id, user_id, input.friend_id, input.game_version.trim(), input.instance_label.trim(), created_at, expires_at],
    ).map_err(db_error)?;
    Ok(Json(InviteView {
        id, from: public_user(&connection, &user_id)?, to: public_user(&connection, &input.friend_id)?,
        game_version: input.game_version, instance_label: input.instance_label, state: "pending".to_owned(),
        created_at, expires_at, incoming: false,
    }))
}

async fn list_invites(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Vec<InviteView>> {
    let user_id = current_user_id(&state, &headers)?;
    let connection = db(&state)?;
    let mut statement = connection.prepare(
        "SELECT id, from_user_id, to_user_id, game_version, instance_label, state, created_at, expires_at
         FROM invites WHERE (from_user_id = ?1 OR to_user_id = ?1) AND expires_at > ?2
         ORDER BY created_at DESC"
    ).map_err(db_error)?;
    let rows = statement.query_map(params![user_id, now()], |row| Ok((
        row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?,
        row.get::<_, String>(3)?, row.get::<_, String>(4)?, row.get::<_, String>(5)?,
        row.get::<_, i64>(6)?, row.get::<_, i64>(7)?,
    ))).map_err(db_error)?.collect::<Result<Vec<_>, _>>().map_err(db_error)?;
    let mut invites = Vec::with_capacity(rows.len());
    for (id, from_id, to_id, game_version, instance_label, state, created_at, expires_at) in rows {
        invites.push(InviteView {
            id,
            from: public_user(&connection, &from_id)?,
            to: public_user(&connection, &to_id)?,
            game_version, instance_label, state, created_at, expires_at,
            incoming: to_id == user_id,
        });
    }
    Ok(Json(invites))
}

async fn accept_invite(
    State(state): State<AppState>,
    headers: HeaderMap,
    RoutePath(invite_id): RoutePath<String>,
) -> Result<StatusCode, ApiError> {
    let user_id = current_user_id(&state, &headers)?;
    let changed = db(&state)?.execute(
        "UPDATE invites SET state = 'accepted'
         WHERE id = ?1 AND to_user_id = ?2 AND state = 'pending' AND expires_at > ?3",
        params![invite_id, user_id, now()],
    ).map_err(db_error)?;
    if changed == 0 { return Err(ApiError::not_found("Приглашение не найдено или истекло.")); }
    Ok(StatusCode::NO_CONTENT)
}

async fn decline_invite(
    State(state): State<AppState>,
    headers: HeaderMap,
    RoutePath(invite_id): RoutePath<String>,
) -> Result<StatusCode, ApiError> {
    let user_id = current_user_id(&state, &headers)?;
    let changed = db(&state)?.execute(
        "UPDATE invites SET state = 'declined'
         WHERE id = ?1 AND to_user_id = ?2 AND state = 'pending'",
        params![invite_id, user_id],
    ).map_err(db_error)?;
    if changed == 0 { return Err(ApiError::not_found("Приглашение не найдено.")); }
    Ok(StatusCode::NO_CONTENT)
}

async fn revoke_invite(
    State(state): State<AppState>,
    headers: HeaderMap,
    RoutePath(invite_id): RoutePath<String>,
) -> Result<StatusCode, ApiError> {
    let user_id = current_user_id(&state, &headers)?;
    let changed = db(&state)?.execute(
        "DELETE FROM invites WHERE id = ?1 AND from_user_id = ?2",
        params![invite_id, user_id],
    ).map_err(db_error)?;
    if changed == 0 { return Err(ApiError::not_found("Приглашение не найдено.")); }
    Ok(StatusCode::NO_CONTENT)
}

fn initialize_database(path: &Path) -> Result<Connection, Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let connection = Connection::open(path)?;
    connection.busy_timeout(std::time::Duration::from_secs(5))?;
    connection.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = ON;
         PRAGMA synchronous = NORMAL;
         CREATE TABLE IF NOT EXISTS users (
           id TEXT PRIMARY KEY NOT NULL,
           username TEXT NOT NULL COLLATE NOCASE UNIQUE,
           display_name TEXT NOT NULL,
           password_hash TEXT NOT NULL,
           created_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS identity_keys (
           public_key TEXT PRIMARY KEY NOT NULL,
           user_id TEXT NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
           created_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS auth_challenges (
           public_key TEXT PRIMARY KEY NOT NULL,
           challenge TEXT NOT NULL,
           expires_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS sessions (
           token_hash TEXT PRIMARY KEY NOT NULL,
           user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
           expires_at INTEGER NOT NULL,
           created_at INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS sessions_user_idx ON sessions(user_id);
         CREATE TABLE IF NOT EXISTS friend_requests (
           id TEXT PRIMARY KEY NOT NULL,
           from_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
           to_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
           created_at INTEGER NOT NULL,
           UNIQUE(from_user_id, to_user_id),
           CHECK(from_user_id != to_user_id)
         );
         CREATE INDEX IF NOT EXISTS requests_to_idx ON friend_requests(to_user_id, created_at);
         CREATE TABLE IF NOT EXISTS friendships (
           user_low TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
           user_high TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
           created_at INTEGER NOT NULL,
           PRIMARY KEY(user_low, user_high),
           CHECK(user_low < user_high)
         );
         CREATE TABLE IF NOT EXISTS blocks (
           blocker_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
           blocked_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
           created_at INTEGER NOT NULL,
           PRIMARY KEY(blocker_id, blocked_id),
           CHECK(blocker_id != blocked_id)
         );
         CREATE TABLE IF NOT EXISTS presence (
           user_id TEXT PRIMARY KEY NOT NULL REFERENCES users(id) ON DELETE CASCADE,
           status TEXT NOT NULL,
           activity TEXT,
           game_version TEXT,
           instance_label TEXT,
           visibility TEXT NOT NULL,
           updated_at INTEGER NOT NULL,
           expires_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS invites (
           id TEXT PRIMARY KEY NOT NULL,
           from_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
           to_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
           game_version TEXT NOT NULL,
           instance_label TEXT NOT NULL,
           state TEXT NOT NULL,
           created_at INTEGER NOT NULL,
           expires_at INTEGER NOT NULL,
           CHECK(from_user_id != to_user_id)
         );
         CREATE INDEX IF NOT EXISTS invites_to_idx ON invites(to_user_id, expires_at);"
    )?;
    Ok(connection)
}

fn app() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/v1/auth/challenge", post(auth_challenge))
        .route("/v1/auth/identify", post(identify))
        .route("/v1/auth/logout", post(logout))
        .route("/v1/me", get(me))
        .route("/v1/users/search", get(search_users))
        .route("/v1/friends", get(list_friends))
        .route("/v1/friends/requests", get(list_friend_requests).post(send_friend_request))
        .route("/v1/friends/requests/{id}/accept", post(accept_friend_request))
        .route("/v1/friends/requests/{id}/reject", post(reject_friend_request))
        .route("/v1/friends/{id}", delete(remove_friend))
        .route("/v1/blocks/{id}", post(block_user).delete(unblock_user))
        .route("/v1/presence", post(set_presence))
        .route("/v1/presence/heartbeat", post(heartbeat))
        .route("/v1/invites", get(list_invites).post(create_invite))
        .route("/v1/invites/{id}/accept", post(accept_invite))
        .route("/v1/invites/{id}/decline", post(decline_invite))
        .route("/v1/invites/{id}", delete(revoke_invite))
        .layer(DefaultBodyLimit::max(32 * 1024))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(env::var("RUST_LOG").unwrap_or_else(|_| "glowstone_social=info,tower_http=info".to_owned()))
        .init();

    let database_path = env::var("GLOWSTONE_SOCIAL_DB").unwrap_or_else(|_| "./data/glowstone-social.sqlite3".to_owned());
    let bind: SocketAddr = env::var("GLOWSTONE_SOCIAL_BIND")
        .unwrap_or_else(|_| "127.0.0.1:8080".to_owned())
        .parse()?;
    let connection = initialize_database(Path::new(&database_path))?;
    let state = AppState { db: Arc::new(Mutex::new(connection)) };
    let listener = tokio::net::TcpListener::bind(bind).await?;
    tracing::info!("Glowstone Social listening on {}", listener.local_addr()?);
    axum::serve(listener, app().with_state(state)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friend_codes_are_short_and_deterministic() {
        let code = friend_code(&[7_u8; 32]);
        assert_eq!(code.len(), 16);
        assert!(code.starts_with('g'));
        assert_eq!(code, friend_code(&[7_u8; 32]));
        assert_ne!(code, friend_code(&[8_u8; 32]));
    }

    #[test]
    fn display_name_rejects_control_characters_and_empty_values() {
        assert!(display_name_valid("Glowstone Player"));
        assert!(!display_name_valid(""));
        assert!(!display_name_valid("bad\nname"));
    }

    #[test]
    fn pair_order_is_stable() {
        assert_eq!(ordered_pair("b", "a"), ("a".into(), "b".into()));
        assert_eq!(ordered_pair("a", "b"), ("a".into(), "b".into()));
    }

    #[test]
    fn bearer_tokens_are_never_stored_as_plaintext() {
        let token = new_token();
        assert_ne!(token_hash(&token), token);
        assert_eq!(token_hash(&token), token_hash(&token));
    }
}
