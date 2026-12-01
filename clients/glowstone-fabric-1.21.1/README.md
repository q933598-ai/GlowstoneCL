# Glowstone Client — Fabric 1.21.1 adapter

This is the first in-game adapter for Glowstone Java. It targets Minecraft **1.21.1**
using Fabric Loader and Fabric API. It depends on `../glowstone-core`, a Minecraft- and
loader-independent Java library that contains the shared module lifecycle, settings
and keybind model.

## In-game features

- Right Shift opens and closes the Glowstone ClickGUI.
- Module list with working enable/disable toggles.
- Brand HUD with adjustable panel opacity.
- Stats HUD with FPS and player-coordinate toggles.
- The GUI reads module metadata and settings from Glowstone Core.
- English and Russian keybind translations.

## Packaging

The remapped client JAR includes:
- Glowstone Core as a nested library JAR;
- Fabric API as a nested mod JAR, including the Fabric API modules used by the client.

A player needs a Minecraft 1.21.1 **Fabric Loader** profile. Fabric API does not need
to be installed separately.

## Build

Install a JDK 25 and Gradle 9.7.1 or newer, then run:

    gradle --no-daemon -p clients/glowstone-core clean test jar
    gradle --no-daemon -p clients/glowstone-fabric-1.21.1 clean build

The remapped client mod JAR is written to:

    build/libs/glowstone-client-fabric-1.21.1-0.1.0.jar

GlowstoneCL installs this JAR into the selected profile's `mods/` directory on the
first launch. The launcher checks the published SHA-256 sidecar and validates the
Fabric mod manifest before placing the file. It tracks its own installation and will
not overwrite an unrelated file that happens to use the same filename.

This adapter is a development baseline, not broad version support. Other Minecraft
versions and loaders are rejected until matching adapters are implemented.
