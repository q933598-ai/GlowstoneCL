# Glowstone Social service

This is the first self-hostable Glowstone Social server. It is a standalone HTTP API used by GlowstoneCL; it does not depend on Microsoft login and never receives Microsoft access or refresh tokens.

## Included API

- Glowstone ID registration and password login.
- Opaque 30-day bearer sessions. The server stores only SHA-256 token hashes; the client should keep the bearer token in the operating system credential store.
- User lookup by Glowstone ID, friend requests, accept/reject, friend removal and blocking.
- Online/busy/invisible presence, activity metadata and a short-lived heartbeat. Stale presence automatically expires.
- Five-minute friend-only world-invite records with accept, decline and revoke operations.

The current invite service carries only a session label and Minecraft version. It is a notification/authorization primitive; it does not create a network path into a Minecraft world. Encrypted peer transport and the loopback-only Minecraft tunnel are a separate future milestone.

## Run locally

Requirements: Rust 1.88+.

    cargo run -p glowstone-social

Defaults are 127.0.0.1:8080 and ./data/glowstone-social.sqlite3.

Environment variables:

- GLOWSTONE_SOCIAL_BIND — listen address; keep it on loopback behind a TLS reverse proxy in production.
- GLOWSTONE_SOCIAL_DB — SQLite database file.
- RUST_LOG — tracing filter.

The service creates its SQLite schema on first run and enables foreign keys and WAL mode.

## Docker

    docker compose up -d --build

The compose file publishes the API only on host loopback (127.0.0.1:8080). Put Caddy, nginx or another TLS reverse proxy in front of it. Do not expose port 8080 directly to the public internet.

Example Caddy site:

    social.example.com {
        reverse_proxy 127.0.0.1:8080
    }

Use your own domain and valid TLS certificate. Set the same https://social.example.com server URL in GlowstoneCL. For local development, the desktop client permits plain HTTP only for loopback addresses.

## Security notes

- Passwords are hashed with Argon2id defaults. Password length is 10–128 bytes.
- The API never accepts Microsoft credentials, Minecraft access tokens or refresh tokens.
- Session secrets are random opaque values and are stored as SHA-256 hashes in SQLite. Logout revokes the current session.
- Friend operations are ownership-checked on the server. Blocks remove existing friendship and pending requests in both directions.
- Presence is visible only to friends when the user has not selected invisible/nobody.
- Invite records expire after five minutes and can only be sent to accepted friends.
- Use HTTPS outside loopback. Back up the SQLite volume and restrict access to it.

This is an initial implementation, not a public-service launch checklist. Before operating a public instance, add deployment-specific request rate limiting, registration abuse controls, backups/restore tests, account recovery, moderation/report workflows and a security review.
