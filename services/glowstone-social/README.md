# Glowstone Social service

This is the self-hostable Social API used by GlowstoneCL. The desktop app automatically provisions an Ed25519 identity for the currently selected Minecraft profile. Users do not enter a separate Glowstone ID or Social password.

## Included API

- Ed25519 challenge-response identity authentication. The client keeps its private key in the OS credential store; the service stores the public key and derives a short friend code from its fingerprint.
- Opaque 30-day bearer sessions. The server stores only SHA-256 token hashes.
- User lookup by generated friend code, friend requests, accept/reject, friend removal and blocking.
- Online/busy/invisible presence, activity metadata and a short-lived heartbeat. Stale presence automatically expires.
- Five-minute friend-only world-invite notifications with accept, decline and revoke operations.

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

Use your own domain and valid TLS certificate. Set the same https://social.example.com server URL once in GlowstoneCL. For local development, the desktop client permits plain HTTP only for loopback addresses.

## Security notes

- The service issues a one-time challenge to a public Ed25519 key and accepts authentication only with a valid signature.
- Private keys are stored only in the client's OS credential store; the service never receives them.
- No Microsoft credentials, Minecraft access tokens or refresh tokens are accepted.
- Session secrets are random opaque values and are stored as SHA-256 hashes in SQLite.
- Friend operations are ownership-checked on the server. Blocks remove existing relationships and pending requests in both directions.
- Presence is visible only to friends when the user has not selected invisible/nobody.
- Invite records expire after five minutes and can only be sent to accepted friends.
- Use HTTPS outside loopback. Back up the SQLite volume and restrict access to it.

This is an initial implementation, not a public-service launch checklist. Before operating a public instance, add deployment-specific request rate limiting, challenge abuse controls, key recovery/migration, backups/restore tests, moderation/report workflows, and an independent security review.
