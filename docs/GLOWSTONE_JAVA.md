# Glowstone Java

Glowstone Java is a Minecraft Java client distribution layered on top of an official
Minecraft Java version. It is not itself a mod loader.

## Architecture: one core, many adapters

Glowstone is designed as **one shared client**, not a separately reimplemented client
for every Minecraft version.

- **Glowstone Core** contains version-independent client logic: feature lifecycle,
  feature registry, configuration-facing state and other systems that do not need
  Minecraft classes.
- **Version adapters** bridge the core to the changing Minecraft internals (rendering,
  input, player/world access, networking hooks and other game APIs).
- **Loader adapters** provide the integration entrypoint for Fabric, Forge, NeoForge,
  Quilt or a supported Vanilla injection/patching strategy.
- **GlowstoneCL** selects and installs a compatible combination for each profile.

Conceptually:

`Minecraft version + loader -> adapter -> Glowstone Core`

A feature such as cosmetics or a HUD should be implemented in the shared core where
possible. Only the small part that talks to Minecraft internals belongs in an adapter.
When a Minecraft API changes, the adapter is updated rather than duplicating the whole
feature.

## Shared core module

The Java library lives in `clients/glowstone-core/`. It must not depend on Minecraft,
Fabric, Forge, Quilt, rendering libraries or launcher/Rust code.

The core currently owns the common `ClientFeature` lifecycle and `FeatureRegistry`.
It is compiled to **Java 8 bytecode** as a compatibility baseline, allowing it to be
loaded by old Java 8-era Minecraft versions as well as newer Java runtimes. This does
not mean every adapter or every Minecraft version runs on Java 8: each adapter still
uses the Java runtime and toolchain required by its target game version.

New shared systems should remain free of version-specific classes. If a feature needs
Minecraft data, define a small abstraction in the core and implement its bridge in
the adapter.

## Separate client and mod-loader layers

Every Java profile has two independent choices:

- **Client distribution**: Vanilla or Glowstone.
- **Third-party mod loader**: Vanilla, Fabric, Forge, NeoForge or Quilt.

This allows combinations such as Glowstone + Fabric. Glowstone's own features belong
to the client distribution; third-party JAR mods continue to use the selected loader
and the existing per-instance `mods/` directory.

Modrinth and CurseForge integrations must keep filtering by Minecraft version and
selected mod loader. Glowstone must not replace Fabric, Forge, NeoForge or Quilt, and
must not cause incompatible JARs to be installed.

## Adapter model

Adapters declare the Minecraft versions and loaders they support. They are responsible
for mapping shared core concepts to the APIs available in that game generation.

The first adapter is `clients/glowstone-fabric-1.21.1/`. It currently targets only
Minecraft 1.21.1 with Fabric Loader and Fabric API. It uses Mojang mappings and Java 21
bytecode, and its first game-side feature is a minimal brand HUD marker.

Future adapters can target other version families (for example 1.8.9, 1.12.2, 1.16.5,
1.20.1 and later releases) and other loader combinations. Those targets are plans, not
implemented compatibility claims.

## Persistence and migration

The selected distribution is stored as the `client` field in each instance record.
The field is serde-defaulted to `vanilla`, so existing profiles and older
`state.json` files retain their current behavior.

`store::create_instance` continues to create Vanilla profiles. New code that
explicitly creates a Glowstone profile uses `store::create_instance_with_client`.

## Runtime installation

The launcher must resolve a compatible adapter rather than assume that one binary
works with every Minecraft generation. The eventual installer should:

1. resolve the selected Minecraft version and a compatible version/loader adapter;
2. install adapter and client files into that instance only;
3. leave Mojang's shared libraries and other profiles untouched;
4. preserve the selected Fabric/Forge/NeoForge/Quilt loader when present;
5. validate third-party mod compatibility against both Minecraft version and loader;
6. fail clearly when an adapter or requested mod is not compatible.

The current launcher still blocks starting Glowstone profiles because installation,
integrity verification and runtime wiring are not finished.

## Remaining work

- Add adapter metadata for supported Minecraft versions, loaders, artifacts and hashes.
- Add a runtime bridge API for rendering, input, player/world state and other game hooks.
- Add core configuration, keybinds, persisted feature state and more shared client modules.
- Publish and safely install version/loader adapter artifacts per profile.
- Implement and test adapters for older Minecraft generations and additional loaders.
- Decide and implement the Vanilla integration strategy separately.
