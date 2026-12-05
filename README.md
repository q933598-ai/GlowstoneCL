# GlowstoneCL

**Universal Minecraft Launcher built with Rust.**

GlowstoneCL is a desktop launcher for two separate game platforms:

- **Minecraft Java Edition** — Vanilla, Forge, NeoForge, Fabric and Quilt.
- **Horizon** — the official Rust-based Minecraft runtime, launched through Horizon's Launch API.
- **Horizon Offline** — a separately signed, unofficial offline fork for local/offline profiles, currently pinned to Minecraft 26.3 and Java 25.

The project targets **Windows and Linux**. On Linux, the desktop app supports native Wayland and X11 backends; XWayland is not required by the Wayland backend.

## Current implementation

The `test/glowstonecl` branch includes:

- a native Iced desktop interface with a dark graphite and warm amber liquid-glass visual system, a three-column launcher dashboard, a custom glowstone-block SVG brand mark, and SVG icons;
- the bundled **Monocraft** pixel font (including Cyrillic), loaded directly by Iced on startup; its SIL Open Font License is included in `crates/glowstone-desktop/assets/fonts/Monocraft-OFL.txt`;
- local instance creation, selection, isolated workspaces and safe deletion to a local trash directory;
- **official Minecraft Java installation and launch** through CrustCore: Mojang version metadata, client files, libraries, assets and matching Java runtimes are downloaded as needed;
- first-launch installation and launch of Vanilla, Fabric, Quilt, Forge and NeoForge profiles;
- **Horizon installation and launch**: the selected official game release (Nightly or tagged version) is downloaded, its Ed25519 signature and archive SHA-256 are checked, and the binary's Launch API is queried before use;
- **Horizon Offline** installation and launch from a separate signed fork, without Microsoft session injection; it imports existing local Minecraft 26.3 files from .minecraft or Prism/MultiMC and does not download the client jar for an offline profile;
- Java version catalogue from Mojang, including `release`, `snapshot`, `old_beta` and `old_alpha`; Horizon catalogues from the official and offline-fork GitHub game releases, with pagination and install-by-selected-release ID;
- **Modrinth mod catalogue and installer** for Java profiles with Fabric, Forge, NeoForge and Quilt: search is filtered by the instance's Minecraft version and loader, compatible JARs and required Modrinth dependencies are installed into that instance's `mods/` directory, SHA-1/SHA-512 hashes are checked, project icons are cached, and the launcher tracks/removes only the files it installed;
- **Horizon Registry content-mod catalogue** for Horizon and Horizon Offline profiles: reviewed `kind = mod` HMODs for Minecraft 26.3 are searched and installed into that instance's `horizon-mods/` directory, with SHA-256, revoked-file, package manifest, ID, version and API checks. GlowstoneCL enables installed mods through `horizon-mods.txt`. Signed packages are shown but not installed yet because minisign verification is not implemented; native-mod and WebAssembly packages are not installed by this content-only path;
- a per-instance **Моды** action on every non-Vanilla Java or Horizon build card; Vanilla Java profiles correctly have no mod-install action;
- automatic download of the Mojang game files and Java version required by official Horizon, followed by resource preparation and launch through `--session-stdin`;
- Microsoft browser sign-in through CrustCore using the official Minecraft Launcher public client by default (optional custom Client ID), followed by Xbox Live, XSTS and Minecraft Services, including ownership / Game Pass checks;
- Microsoft refresh-token storage in the operating system credential store, with session refresh before launching a game;
- **Glowstone Social** follows the selected Minecraft profile (Microsoft or Offline): the launcher silently provisions a profile-scoped service identity, stores its random credential in the OS credential store, and shows a shareable friend code. There is no separate Glowstone ID registration or Social password screen. Friend requests, friend/block management, online/busy/invisible presence and short-lived friend-only invitation notifications are included. Its Axum + SQLite server lives in `services/glowstone-social`; remote endpoints require HTTPS. A Social server URL must be configured once until a public endpoint is deployed. Invitations are notifications only for now — the encrypted P2P world tunnel is not implemented yet;
- offline profiles for Java offline-mode play and the separate Horizon Offline fork;
- a skin wardrobe for offline and Microsoft profiles, with per-profile PNG collections, current-skin sync for Microsoft accounts, official Minecraft Services upload, a mouse-rotatable 3D player, compact 3D previews for the other saved skins, and decoded-pixel deduplication so PNG re-encoding does not create duplicate Microsoft skins. The selected skin preview rotates by dragging with the mouse; miniature 3D previews are shown for saved skins. Offline skins are applied directly by Horizon Offline. For ordinary Minecraft Java, GlowstoneCL uses the standalone [OfflineSkinInjector](https://github.com/NaivG/OfflineSkinInjector) Java agent: no Fabric/Forge skin mod is installed and no `mods/` folder entry is needed. Its upstream 0.1.2 JAR is downloaded on demand and checked against a pinned SHA-256 before launch. The injector works at runtime with supported authlib generations across Vanilla and mod-loader clients; the skin is client-side only;
- a Prism-style build library with a compact create action, a separate create form, context-click creation, saved favourite profiles, and Java version filters for releases, snapshots, old beta and alpha/classic versions;
- Java runtime settings: Mojang-managed Java, Eclipse Temurin (Adoptium), Azul Zulu, Amazon Corretto, BellSoft Liberica, Microsoft OpenJDK or a local executable. Alternative JDKs are selected for the exact Java major required by Minecraft, downloaded through Foojay Disco API, SHA-256 verified and cached separately from game instances;
- shared minimum/maximum RAM and JVM argument defaults for new profiles, plus independent per-instance overrides; a per-instance Java executable takes priority over the global provider selection;
- per-instance settings from the build card: minimum/maximum Java memory, an optional Java executable override, JVM and game arguments, window resolution, environment variables, and the Java mod loader; settings are saved separately for every instance and applied on the next launch;
- per-instance content management: browse and delete saved worlds, open the saves/screenshots/mods directories, preview and remove screenshots, and manage the Java multiplayer server list through the standard compressed NBT `servers.dat` format. The Create World action launches that profile; the actual world is created in Minecraft's Singleplayer menu;
- an installed Java mod inventory that scans every JAR in the selected instance's `mods/` folder, including manually copied and modpack files, with safe removal and manifest cleanup for Modrinth-managed entries;
- subtle animated ambient background lighting, a fade between pages, and animated overlays that also work with user-selected wallpapers;
- Discord Rich Presence uses one shared Application ID compiled into the launcher, reconnects when the desktop Discord client restarts, and switches between launcher and in-game profile status;
- a centered live launch diagnostics window for Java and Horizon: CrustCore preparation events, Minecraft `logs/latest.log` tail, Horizon stdout/stderr, final exit status, and copyable error/full-log actions;
- user-selectable wallpaper images, plus bundled preset discovery from `crates/glowstone-desktop/assets/backgrounds/` (the folder currently contains instructions and awaits artwork);
- opt-in **local-only diagnostics**: selected launch errors can be stored in `diagnostics/errors.log` after basic token/path redaction; this build does not upload telemetry to a remote server;

- a GitHub commit changelog in Settings and News, with automatic checks whenever News is opened and a manual check button; binary self-updating is not available until signed release assets are published;
- a language selector for Russian and English; primary navigation/profile labels are translated, while full-screen translation remains in progress;
- persistent Recent Play history for Java and Horizon launches, with quick relaunch actions;
- a first **Glowstone Java client adapter** for Minecraft 1.21.1 + Fabric. GlowstoneCL downloads its release JAR on first launch, validates the sidecar SHA-256 and Fabric manifest, installs it only into that profile's `mods/` folder, and leaves unrelated user mods untouched. In game it provides a compact Right Shift ClickGUI, a safe Glowstone label while F3 is open, module toggles, an FPS/coordinates HUD, four draggable vanilla-style armor inventory slots (positioned with F6 HUD Editor), a local-player name tag injected into the F5 player-model render pass, potion-effect countdowns cached per game tick and drawn over vanilla effect icons, dimension-aware world waypoints (F7 manager / F8 quick-add) synchronized into Xaero's active map waypoint set with modern and legacy API support, AppleSkin-style hunger restoration outlines drawn around the exact vanilla food icons with selectable highlight colors, and cached world-marker labels to reduce per-frame allocations, FPS/coordinates that move up when the brand panel is disabled, and a visible Glowstone Client label while F3 is open;
- a **Modrinth modpack catalogue and .mrpack installer**. Each import creates a new Java instance, validates pack paths, file sizes and hashes, extracts client overrides, and pins the loader build specified by the pack index.

The Horizon game binary is currently provided for **Linux x86_64** and **Windows x64**. The Java backend supports the platform/runtime combinations provided by CrustCore.

## Not implemented yet

- full modpack export and automatic modpack updates;
- automatic updates for installed mods;
- a detailed download queue/progress view and log/crash-report browser;
- import/export of complete instances and packaged installers for GlowstoneCL;

Java, official Horizon and Horizon Offline remain separate runtimes: Java JAR mods are not automatically Horizon mods, and the offline fork is not interchangeable with the official client.

## Requirements

- Rust stable, minimum 1.88 (Rust 2024 edition).
- Linux: Wayland or X11 development libraries; see [docs/LINUX.md](docs/LINUX.md).
- Windows: MSVC Build Tools and Windows SDK for the MSVC target.
- No external UI font installation is required; Monocraft is bundled with GlowstoneCL.

### CachyOS / Arch Linux

    sudo pacman -S --needed rustup git wayland libxkbcommon libx11 libxrandr libxinerama libxcursor libxi vulkan-icd-loader

    rustup default stable

## Run

Force native Wayland for the GlowstoneCL window:

    cargo run -p glowstonecl -- --backend wayland

Force X11 for the GlowstoneCL window:

    cargo run -p glowstonecl -- --backend x11

Run with automatic backend selection (Wayland is preferred when its compositor socket is reachable; otherwise X11 is used when `DISPLAY` is available):

    cargo run -p glowstonecl

You can also explicitly request automatic selection with `--backend auto`.

The backend switch applies to GlowstoneCL only. The original `DISPLAY` / `WAYLAND_DISPLAY` value is restored on Java and Horizon game processes, so the game receives the desktop session environment and can select its own supported backend.

## Discord Rich Presence

GlowstoneCL uses one shared Discord Application ID compiled into the launcher. Players do not need to create their own Discord application or enter an ID; they only need to enable Rich Presence in Settings and keep the desktop Discord client running. The ID is used only for the local Discord RPC connection. Never put a Discord Client Secret or bot token in the launcher.

**Policy note:** Discord's Developer Terms classify the Application ID as developer credentials and state that developer credentials may not be embedded in open-source projects. Review the current [Discord Developer Terms](https://support-dev.discord.com/hc/en-us/articles/8562894815383-Discord-Developer-Terms-of-Service) before distributing builds with a compiled-in ID.

## Local data

On Linux, application state and game files are stored under:

    ~/.local/share/GlowstoneCL/

The `state.json` file contains instance metadata, local account profiles and the Microsoft public Client ID. Microsoft refresh tokens are stored separately through the platform credential store (Secret Service on Linux, Windows Credential Manager on Windows). Short-lived Minecraft access tokens are held in memory and are not written to `state.json`. Glowstone Social's automatically-generated per-profile credentials are stored separately in the OS credential store and are never shown to the user or written to `state.json`. These credentials are currently local to one launcher installation.

Each instance has a separate game directory under `instances/<uuid>/`. Imported Modrinth modpacks retain their exact loader build pin in instance metadata. Recent launch history is stored separately in `recent-plays.json`; favourites remain part of `state.json`. Java, official Horizon and Horizon Offline use separate launch paths, caches and loader models.

## Microsoft sign-in setup

A custom Microsoft Application (client) ID is optional. GlowstoneCL uses CrustCore's official Minecraft Launcher public client ID by default; custom Entra registrations may require Minecraft Services approval. See [docs/ACCOUNTS.md](docs/ACCOUNTS.md). GlowstoneCL does not use or embed a Client Secret.

## Workspace

- `crates/glowstone-core` — shared game and loader domain types.
- `crates/glowstone-desktop` — native Iced launcher, local storage, authentication and game backends.
- `services/glowstone-social` — standalone Axum/SQLite API for automatically provisioned profile identities, friends, presence and invites; deployment notes are in its README.
- `clients/glowstone-core` — shared Java client core and platform-independent feature API (Java 8 bytecode baseline).
- `clients/glowstone-fabric-1.21.1` — first Minecraft version/loader adapter, bridging Glowstone Core to Fabric on 1.21.1.
- `docs/ARCHITECTURE.md` — runtime and security boundaries.
- `docs/LINUX.md` — Wayland/X11 support and build dependencies.
- `docs/ACCOUNTS.md` — Microsoft app registration and account notes.

## Planned integrations

| Area | Status |
|---|---|
| Minecraft Java download and launch | Implemented through CrustCore |
| Vanilla, Fabric, Quilt, Forge and NeoForge | Implemented in the launch backend |
| Official Horizon runtime and Launch API | Implemented for Linux x86_64 and Windows x64 |
| Horizon Offline fork | Implemented as a separate runtime; requires local Minecraft 26.3 + Java 25 |
| Microsoft browser sign-in (official client by default) and token refresh | Implemented |
| Modrinth Java mod catalogue and installation | Implemented for Fabric, Forge, NeoForge and Quilt; version/loader filtered |
| Required Modrinth mod dependencies, cached icons and file hash verification | Implemented |
| Modrinth .mrpack discovery and isolated Java-profile installation | Implemented; loader build and file hashes are pinned/verified |
| Horizon Registry content-HMOD catalogue, SHA-256 and manifest checks | Implemented for unsigned Minecraft 26.3 content mods |
| Per-instance mod action on non-Vanilla Java and Horizon builds | Implemented |
| Native Horizon mod builds, signed HMOD verification and WebAssembly HMOD support | Planned |
| Horizon modpack conversion and modpack updates | Planned |
| Automatic mod updates and detailed download queue/progress UI | Planned |
| Glowstone Social: selected-profile connection, friend codes, requests, presence and short-lived invitation notifications | Implemented (initial self-hosted service + desktop client) |
| Encrypted P2P multiplayer world transport, NAT traversal and Minecraft loopback tunnel | Planned |
| Download queue, detailed progress and logs UI | Planned |
| Installers and distribution packages | Planned |

## Third-party components

The F5 local-player nameplate visibility hook is adapted from [Fix85/SelfNametag](https://github.com/Fix85/SelfNametag) (MIT); the copyright notice and full license text are in [THIRD_PARTY_NOTICES.md](clients/glowstone-fabric-1.21.1/THIRD_PARTY_NOTICES.md). Offline Java skin rendering uses the separate [OfflineSkinInjector](https://github.com/NaivG/OfflineSkinInjector) project (GPL-3.0). GlowstoneCL downloads its unmodified upstream release JAR at runtime and verifies its SHA-256; the JAR includes the GPL-3.0 license. See the upstream repository for its source and compatibility table. Horizon Offline uses its own built-in local-skin interface and does not need this agent.

## Licensing

GlowstoneCL source code is licensed under MIT. Third-party libraries, game files, mod files, APIs and trademarks remain subject to their respective owners' terms and licenses.
