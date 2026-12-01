# Glowstone Core

The shared Java client library for all Glowstone Minecraft adapters.

## Responsibilities

- version-independent feature lifecycle and enabled state;
- feature registration and lookup;
- common configuration and keybind abstractions as they are introduced;
- shared systems that must not depend on Minecraft or a mod loader.

## Compatibility rules

- No compile-time dependency on Minecraft, Fabric, Forge, NeoForge, Quilt or rendering APIs.
- Keep the implementation compatible with Java 8 language/API level.
- Put game-version-specific hooks and mappings in adapter modules.
- Keep loader-specific entrypoints in loader adapters.

The current first consumer is `../glowstone-fabric-1.21.1`, which uses this module
through a Gradle composite build.
