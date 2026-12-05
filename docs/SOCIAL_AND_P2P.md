# Glowstone Social and Peer-to-Peer Multiplayer

Status: the first Glowstone Social account, friend, presence and invite API plus the desktop Social page are implemented. The encrypted P2P transport and Minecraft world tunnel are still planned.

## Current Social implementation

The Rust service lives in `services/glowstone-social` and is a separate workspace member. It uses Axum and SQLite; it can run locally or through the included Docker Compose setup.

Implemented in this milestone:

- Independent Glowstone ID registration and password login. It does not depend on Microsoft login and does not receive Microsoft passwords or access/refresh tokens.
- Password hashing with Argon2id and opaque, expiring bearer sessions. The database stores a SHA-256 hash of each session token; the desktop app stores the token itself in the operating system credential store.
- Exact Glowstone ID lookup, friend requests, accept/reject, removal and block/unblock.
- Online, busy and invisible states; activity and optional game/version/instance labels; friends-only or nobody visibility.
- Short-lived presence heartbeats; stale presence expires automatically.
- Five-minute friend-only invitation records, with accept, decline and revoke actions.
- A desktop page with registration/login, account persistence, friends, requests, presence controls and invitations.

The current client refreshes dashboard and presence while the launcher is open. The Social server can be self-hosted; the launcher accepts HTTP only for localhost/loopback development and requires HTTPS for remote endpoints.

## Running the server

Read [services/glowstone-social/README.md](../services/glowstone-social/README.md). For Docker:

    cd services/glowstone-social
    docker compose up -d --build

The Compose file binds the service to host loopback on port 8080. Place Caddy/nginx or another TLS reverse proxy in front of it for remote access. No public Glowstone Social host is operated by this repository yet.

## P2P world sessions — not implemented yet

Candidate transport: Iroh over QUIC. Iroh is a candidate for encrypted peer connections, NAT traversal/hole-punching and relay fallback, but no dependency is pinned and no client tunnel is active in this milestone.

Proposed join flow:

1. The host chooses a Java instance and a single-player world, then explicitly enables multiplayer hosting.
2. GlowstoneCL starts Minecraft's integrated LAN server and obtains its local listener endpoint. The game process remains responsible for world state and gameplay.
3. The host creates an ephemeral P2P endpoint and requests a short-lived, single-use invitation bound to one friend/account and one session.
4. The invited friend accepts in GlowstoneCL. The service authorizes the invite, then clients establish an authenticated Iroh connection directly when possible, with an encrypted relay fallback.
5. The client-side tunnel forwards the guest's Minecraft TCP connection through the P2P stream to the host's local integrated-server port. The host must approve the connection before it is opened.
6. Invitations expire quickly, are one-use, and can be revoked by the host. A host can disconnect any guest immediately.

Do not expose a raw LAN port to the public internet or run a public unauthenticated TCP proxy. The tunnel must bind to loopback only, validate the invitation/session, cap concurrent peers and bandwidth, and close when Minecraft exits.

## Compatibility and mod safety

Before joining, compare Minecraft version, loader, client distribution and a canonical manifest hash for the relevant mod/config set. Show mismatches clearly. Never silently install or execute a JAR received from a peer. If profile transfer is added later, require explicit consent, strict archive path/size limits, cryptographic hash validation, and a separate review step before launch. The host chooses whether to allow vanilla clients or require an exact modpack match.

## Security and production readiness

- Always use TLS for remote API traffic; the service's Docker port is exposed only on host loopback by default.
- Never send Microsoft credentials or tokens to Glowstone Social.
- Passwords are hashed; bearer session tokens are only stored as hashes on the server and are revocable by logout.
- Friend and invite endpoints validate the authenticated owner; blocks remove existing relationships and requests.
- Presence is friends-only or hidden, never exposes IP addresses, world names or mod lists.
- This is an MVP, not yet ready for unrestricted public registration. Add deployment-level rate limiting, registration abuse protection, recovery and moderation/report flows, backups/restore tests and an independent security review before a public launch.
