# Glowstone Java

Glowstone Java is a Java client distribution layered on top of an official Minecraft
Java version. It is not itself a mod loader.

## Separate client and mod-loader layers

Every Java profile has two independent choices:

- **Client distribution**: Vanilla or Glowstone.
- **Mod loader**: Vanilla, Fabric, Forge, NeoForge or Quilt.

This allows combinations such as Glowstone + Fabric. Glowstone's own client features
belong to the client distribution; third-party JAR mods continue to use the selected
loader and the existing per-instance `mods/` directory.

The Modrinth and CurseForge integrations must keep filtering by the Minecraft version
and selected mod loader. They must not treat Glowstone as a replacement for Fabric,
Forge, NeoForge or Quilt, and must not silently install incompatible JARs.

## Persistence and migration

The selected distribution is stored as the `client` field in each instance record.
The field is serde-defaulted to `vanilla`, so existing profiles and older
`state.json` files retain their current behavior.

`store::create_instance` continues to create Vanilla profiles. New code that
explicitly creates a Glowstone profile uses `store::create_instance_with_client`.

## Runtime architecture

The launcher must not assume one binary or one injection strategy works with every
Minecraft generation. Glowstone Java will use version-family adapters behind a
shared client API. Each adapter is responsible for bridging the shared feature layer
to the relevant Minecraft internals and will declare its supported Minecraft versions.

The eventual installer should:

1. resolve the selected Minecraft version and a compatible Glowstone adapter;
2. install adapter/client files into that instance only;
3. leave Mojang's shared libraries and other profiles untouched;
4. preserve the selected Fabric/Forge/NeoForge/Quilt loader when present;
5. validate third-party mod compatibility against both Minecraft version and loader;
6. fail clearly when an adapter or a requested mod is not compatible.

## Current implementation status

This commit introduces the independent client-distribution domain model, backwards-
compatible profile persistence, and an explicit client-aware profile constructor.
It does **not** yet install or launch Glowstone's in-game client modules. That requires
the Java-side client and version adapters to be implemented and packaged in a later step.


## First version adapter: Fabric / Minecraft 1.21.1

The initial Java module lives in `clients/glowstone-fabric-1.21.1/`. It is a standalone
Gradle/Loom project using Mojang mappings, Java 21 bytecode, Fabric Loader and Fabric
API. Its first in-game feature is a minimal Glowstone brand HUD marker, registered
through the client feature registry.

This is a development baseline, not broad version support. The adapter currently
targets only Minecraft 1.21.1 with Fabric. It does not yet support Vanilla-only
launches, Forge, NeoForge, Quilt or other Minecraft versions.

The separate `.github/workflows/glowstone-java.yml` workflow builds the remapped JAR
and uploads it as a short-lived GitHub Actions artifact for development testing.

## Remaining integration work

- Add a version-adapter manifest describing supported Minecraft versions, loaders,
  artifact URLs and SHA-256 digests.
- Publish signed/release client artifacts and let GlowstoneCL download them safely.
- Install the client into the selected profile without changing Mojang shared files.
- Pass the active Glowstone feature configuration to the game.
- Add a settings screen, keybinds, persisted feature state and more client modules.
- Implement and test separate adapters for older Minecraft generations and for other
  supported mod loaders.
