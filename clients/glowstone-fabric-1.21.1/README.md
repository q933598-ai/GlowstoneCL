# Glowstone Client — Fabric 1.21.1 adapter

This is the first in-game adapter for Glowstone Java. It targets Minecraft **1.21.1**
using Fabric Loader and Fabric API. It depends on `../glowstone-core`, a Minecraft- and
loader-independent Java library that contains the shared feature lifecycle and registry.
The adapter only bridges that shared API to Minecraft 1.21.1 and Fabric.

## Current baseline

- Fabric client entrypoint.
- A small feature registry with unique IDs and enabled state.
- The first feature: a configurable-in-code brand HUD marker.
- Mojang official mappings for Minecraft 1.21.1.
- Java 21 bytecode, while the development Gradle environment runs on Java 25.

## Build

Install a JDK 25 and Gradle 9.7.1 or newer, then run:

    gradle clean build

The remapped client mod JAR is written to:

    build/libs/glowstone-client-fabric-1.21.1-0.1.0.jar

This module is a development baseline, not a published runtime package yet. GlowstoneCL
does not download or install this JAR at launch until the version-adapter manifest,
artifact integrity checks and installer integration are implemented.
