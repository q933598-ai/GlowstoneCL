# Glowstone Social and Peer-to-Peer Multiplayer

Status: design specification. This document does not claim that the social service or P2P tunnel is implemented.

## Goals

Glowstone Social should let people using GlowstoneCL find one another, become friends, see privacy-controlled activity, and invite a friend into a hosted Minecraft world. It must not depend on Microsoft account passwords or expose Microsoft refresh/access tokens to the social backend.

## Identity and account model

- Give every Glowstone account a stable, public, non-secret user ID (for example, `@player123`). Display names can change; user IDs cannot.
- Link a verified Minecraft profile to a Glowstone account after the client completes the existing Microsoft/Xbox/Minecraft entitlement flow. The social service receives the verified profile UUID and minimal display metadata, not Microsoft tokens.
- Issue a dedicated Glowstone session credential. Keep refresh/session secrets in the OS credential store and support device revocation.
- Support account recovery, logout-all-devices, rate limits, and abuse reporting before public launch.

## Presence and privacy

Presence is opt-in and should support:
- Online, offline, busy and invisible states.
- Current activity (Minecraft Java / Horizon / Horizon Offline), game version, and optionally the selected instance name.
- Last seen time only when the user permits it.
- Per-field visibility: everyone, friends, nobody.
- A global invisible switch and per-friend block/mute controls.

Presence should use a short-lived heartbeat over an authenticated WebSocket. The server expires stale sessions automatically; it must not treat a disconnected client as online indefinitely. Do not expose local file paths, IP addresses, server addresses, world names, or mod lists by default.

## Friends API

Minimum server endpoints:
- Register/login Glowstone account and refresh/revoke session.
- Search by exact Glowstone ID or opted-in display-name search.
- Send, accept, reject and cancel friend requests.
- List/remove friends and block/unblock accounts.
- Update privacy settings and user presence.
- Create, expire, accept and revoke world invitations.

Only accepted friends may see friends-only presence or receive friends-only invitations. Requests and invitations need server-side ownership checks and per-account/IP rate limits. Blocking must prevent new requests and invitations in both directions.

## P2P world sessions

Candidate transport: Iroh over QUIC. Iroh provides encrypted peer connections, NAT traversal/hole-punching and relay fallback; the relay forwards encrypted traffic rather than decrypting application payloads. Validate platform support, license, operational cost and current API compatibility before pinning a version.

Proposed join flow:
1. The host chooses a Java instance and a single-player world, then explicitly enables multiplayer hosting.
2. GlowstoneCL starts Minecraft's integrated LAN server and obtains its local listener endpoint. The game process remains responsible for world state and gameplay.
3. The host creates an ephemeral P2P endpoint and requests a short-lived, single-use invitation bound to one friend/account and one session.
4. The invited friend accepts in GlowstoneCL. The service authorizes the invite, then clients establish an authenticated Iroh connection directly when possible, with an encrypted relay fallback.
5. The client-side tunnel forwards the guest's Minecraft TCP connection through the P2P stream to the host's local integrated-server port. The host must approve the connection before it is opened.
6. Invitations expire quickly, are one-use, and can be revoked by the host. A host can disconnect any guest immediately.

Do not expose a raw LAN port to the public internet. Do not run a public unauthenticated TCP proxy. The tunnel must bind to loopback only, validate the invitation/session, cap concurrent peers and bandwidth, and close when Minecraft exits.

## Compatibility and mod safety

Before joining, compare Minecraft version, loader, client distribution and a canonical manifest hash for the relevant mod/config set. Show mismatches clearly. Never silently install or execute a JAR received from a peer. If profile transfer is added later, require explicit consent, strict archive path/size limits, cryptographic hash validation, and a separate review step before launch. The host chooses whether to allow vanilla clients or require an exact modpack match.

## Security checklist

- TLS for the account API and authenticated WebSocket; short-lived access credentials and revocable refresh credentials.
- No Microsoft token, password, client secret, or long-lived private key in logs, command-line arguments, crash reports or social presence payloads.
- Device-bound or account-bound peer identity keys stored using the OS credential store where available.
- Single-use invitations, expiry, replay protection, authenticated peer identity, host approval and block-list checks.
- Strict payload limits, timeouts, rate limiting, connection quotas and graceful cancellation.
- No automatic execution of downloaded content; hash verification is necessary but does not prove a mod is safe.
- Minimal retention of connection metadata, no public IP display, and clear privacy settings.
- Security review and abuse-response process before opening the service to all users.

## Delivery order

1. Glowstone accounts and secure session lifecycle.
2. Friend search, requests, lists, blocks and privacy settings.
3. Online heartbeat and activity cards.
4. Invitation service and friend notifications.
5. Iroh peer connection and a loopback-only Minecraft TCP tunnel.
6. Compatibility checks, host controls, abuse limits and cross-platform tests.
