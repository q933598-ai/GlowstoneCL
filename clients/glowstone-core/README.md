# Glowstone Core

The shared Java client library for all Glowstone Minecraft adapters.

## Responsibilities

- version-independent feature lifecycle and registry;
- user-facing modules grouped by stable categories;
- typed settings with validation and text codecs;
- safe settings snapshots and all-or-nothing loading of known values;
- logical keybinds, modifier chords, conflict detection and action dispatch;
- shared client logic that must not depend on Minecraft or a mod loader.

## Compatibility rules

- No compile-time dependency on Minecraft, Fabric, Forge, NeoForge, Quilt or rendering APIs.
- Keep production code compatible with Java 8 language/API level.
- Use stable logical input identifiers (for example `key.keyboard.r`) in the core; adapters translate them into their game's input system.
- Put game-version-specific hooks and mappings in adapter modules.
- Keep loader-specific entrypoints in loader adapters.

Settings codecs let a loader-specific persistence layer save and restore values without
making the core depend on a particular JSON/configuration library. Unknown setting IDs
are ignored when loading older or newer configurations; known values are validated
before any value is changed.

The current first consumer is `../glowstone-fabric-1.21.1`, which uses this module
through a Gradle composite build. Core unit tests run on the Java 8 API baseline.
