# Glowstone Social and Peer-to-Peer Multiplayer

Status: Social now follows the selected Minecraft profile in the desktop UI. The service identity is created automatically in the background; the user does not create a Glowstone ID or choose a Social password. Friend lists, presence and invite notifications are implemented. Actual peer-to-peer transport and Minecraft world tunnelling are not implemented yet.

## Profile-bound Social

- The Social page uses the account selected in GlowstoneCL (Microsoft or Offline).
- On first connection, the launcher creates a random internal service credential and stores it in the operating-system credential store, scoped to the local Minecraft profile and Social server.
- No Microsoft password, access token or refresh token is sent to the Social service.
- The Minecraft profile name is the display name. The generated short code is a friend code used to find/add that profile; users never register or manage a separate Glowstone account.
- The credentials are local to this installation. A second computer currently creates a separate Social profile; profile migration/export is a future task.
- Offline names and UUIDs are not verified by Mojang. The friend code identifies the generated Social profile, not proof of ownership of an official Minecraft account.
- Until a public service endpoint is deployed, the Social server URL must be configured once in the Social page. Remote endpoints require HTTPS; HTTP is allowed only for localhost development.

The current server API internally provisions a service user using an opaque randomly generated credential. That implementation detail is not exposed as a second login flow in GlowstoneCL.

## Running the server

Read [services/glowstone-social/README.md](../services/glowstone-social/README.md). For Docker:

    cd services/glowstone-social
    docker compose up -d --build

The Compose file binds the service to host loopback on port 8080. Place Caddy/nginx or another TLS reverse proxy in front of it for remote access. No public Glowstone Social host is operated by this repository yet.

## Current Social features

- Automatic profile connection and credential persistence in the OS credential store.
- Friend search by generated friend code, friend requests, accept/reject, removal and blocking.
- Online, busy and invisible states; activity and optional game/version/instance labels.
- Short-lived presence heartbeats; stale presence expires automatically.
- Five-minute friend-only invitation notifications, with accept, decline and revoke actions.

An accepted invitation currently changes its notification state only. It does not yet create a route to the host's Minecraft world.

## P2P world sessions — not implemented yet

Candidate transport: Iroh over QUIC. Iroh is a candidate for encrypted peer connections, NAT traversal/hole-punching and relay fallback, but no dependency is pinned and no client tunnel is active in this milestone.

Proposed join flow:

1. The host chooses a Java instance and a single-player world, then enables multiplayer hosting.
2. GlowstoneCL detects or starts Minecraft's integrated LAN server and obtains its local listener endpoint. The game process remains responsible for world state and gameplay.
3. The host creates an ephemeral P2P endpoint and a short-lived, single-use invitation bound to one friend and one session.
4. The invited friend accepts in GlowstoneCL. The service authorizes the invite, then clients establish an authenticated Iroh connection directly when possible, with an encrypted relay fallback.
5. The client-side tunnel forwards the guest's Minecraft TCP connection through the P2P stream to the host's local integrated-server port. The host approves the connection before it is opened.
6. Invitations expire quickly, are one-use, and can be revoked by the host. A host can disconnect any guest immediately.

Do not expose a raw LAN port to the public internet or run a public unauthenticated TCP proxy. The tunnel must bind to loopback only, validate the invitation/session, cap concurrent peers and bandwidth, and close when Minecraft exits.

## Compatibility and mod safety

Before joining, compare Minecraft version, loader, client distribution and a canonical manifest hash for the relevant mod/config set. Show mismatches clearly. Never silently install or execute a JAR received from a peer. If profile transfer is added later, require explicit consent, strict archive path/size limits, cryptographic hash validation, and a separate review step before launch. The host chooses whether to allow vanilla clients or require an exact modpack match.

## Security and production readiness

- Always use TLS for remote API traffic; the service's Docker port is exposed only on host loopback by default.
- Never send Microsoft credentials or tokens to Glowstone Social.
- Internal per-profile credentials are random and stored in the local OS credential store, not state.json.
- Friend and invite endpoints validate the authenticated owner; blocks remove existing relationships and requests.
- Presence is friends-only or hidden, never exposes IP addresses, world names or mod lists.
- This is not yet a public-service launch checklist. Add deployment-level rate limiting, abuse protection, recovery and moderation/report flows, backups/restore tests and an independent security review before a public launch.
