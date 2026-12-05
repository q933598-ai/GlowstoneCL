# Glowstone Java

Glowstone Java is one shared Minecraft Java client layered on top of a selected
Minecraft version. It is not itself a third-party mod loader.

## Architecture: one core, many adapters

- **Glowstone Core** owns version-independent client logic: module lifecycle, module
  categories, typed settings, settings validation, and logical keybinds.
- **Version adapters** bridge the core to the changing Minecraft internals such as
  rendering, input, player/world access and game events.
- **Loader adapters** provide the integration entrypoint for Fabric, Forge, NeoForge,
  Quilt or a supported Vanilla injection/patching strategy.
- **GlowstoneCL** chooses and installs the compatible adapter in each isolated profile.

A shared feature should be implemented once in the core wherever possible. Only the
small part that talks to Minecraft internals belongs in an adapter.

## Current working test build

The first end-to-end adapter targets **Minecraft 1.21.1 + Fabric**.

It includes:
- Glowstone Core bundled inside the remapped adapter JAR;
- a Right Shift keybind that opens/closes the in-game ClickGUI;
- a module list with working enable/disable toggles;
- Brand HUD with adjustable panel opacity;
- Stats HUD with toggles for FPS and player coordinates;
- English and Russian keybind labels.

The first adapter is intentionally limited to this one version/loader combination.
GlowstoneCL automatically selects 1.21.1 + Fabric when Glowstone is chosen in the
profile creator. Creating a Glowstone profile with a different version or loader is
rejected with a clear message.

## Shared core module

The Java library lives in `clients/glowstone-core/`. It must not depend on Minecraft,
Fabric, Forge, Quilt, rendering libraries or launcher/Rust code.

The core currently owns:
- `ClientFeature` and `ClientModule` lifecycle/metadata;
- stable categories for HUD, Visual, Player, Movement, World and Misc;
- typed settings, codecs, range validation and safe configuration loading;
- logical keybind registration, modifier matching and conflict detection.

Production core code compiles to **Java 8 bytecode** as a compatibility baseline. This
does not mean all adapters run on Java 8: each adapter uses the Java runtime and
toolchain required by its target Minecraft version.

## Adapter model

Adapters declare exactly which Minecraft versions and loaders they support. The
first adapter is `clients/glowstone-fabric-1.21.1/`. It uses Mojang mappings, Java 21
bytecode, Fabric Loader and Fabric API.

Future adapters can target version families such as 1.8.9, 1.12.2, 1.16.5, 1.20.1
and later releases, plus additional loaders. Those targets are plans, not implemented
compatibility claims. The shared core should remain independent of those changes.

## Separate client and mod-loader layers

Each Java profile has two independent choices:

- **Client distribution**: Vanilla or Glowstone.
- **Third-party mod loader**: Vanilla, Fabric, Forge, NeoForge or Quilt.

Glowstone's own modules belong to the client distribution; third-party JAR mods use
the selected loader and the same profile-local `mods/` directory. The Modrinth catalogue filters by the Minecraft version and selected mod loader.

## Automatic installation and integrity checks

For the supported Minecraft 1.21.1 + Fabric profile, GlowstoneCL:

1. downloads the JAR and SHA-256 sidecar from the public `glowstone-dev` GitHub release;
2. validates the checksum and confirms that the JAR contains the expected
   `fabric.mod.json` for Glowstone on Minecraft 1.21.1;
3. installs the verified JAR into that profile's game directory under `mods/`;
4. writes a small per-profile installation marker so it can safely update only the
   JAR it previously installed;
5. refuses to overwrite a file with the same reserved name unless it matches the
   previous Glowstone-managed file or the expected release checksum.

The game directory passed to CrustCore's prepared launch plan is used, so the client
stays isolated to the selected profile. Vanilla Mojang libraries, other instances and
unrelated user mods are not changed.

The workflow publishes a moving **development prerelease** named `glowstone-dev`
after successful branch builds. This is a test channel, not a stable public release.

## Alternative Java runtime providers

The global Java runtime setting supports:

- **Mojang** — CrustCore selects the Java runtime from Mojang version metadata and uses its built-in Azul Zulu fallback when Mojang does not publish a matching runtime.
- **Eclipse Temurin (Adoptium)**, **Azul Zulu**, **Amazon Corretto**, **BellSoft Liberica** and **Microsoft Build of OpenJDK** — packages are discovered from the Foojay Disco API.
- **Custom** — a local Java executable selected by the user.

For an alternative provider, GlowstoneCL reads `javaVersion.majorVersion` from the exact Minecraft version metadata, then requests a matching GA JDK package for the current operating system and CPU architecture. It downloads the provider's direct HTTPS URL, requires the SHA-256 checksum supplied by Foojay, verifies the archive before extraction, and caches the result under the launcher data directory in `java-runtimes/<distribution>/java-<major>/`.

The selected executable is passed to CrustCore as `java.path`, so the same runtime is also used when Forge or NeoForge needs Java during loader installation. A Java executable configured in an individual instance takes priority over the global provider. RAM and JVM defaults are copied into new instances; changing the provider affects instances that do not have their own Java path.

The launcher currently installs JDK archives rather than JRE-only packages. This keeps the Java compiler and tools available for mod-loader installers while still providing the JVM required to run Minecraft. Installed runtimes are reused from the local cache; runtime update management is separate future work.

## Remaining work

- Add runtime bridges for rendering and input across other Minecraft generations.
- Add more modules: cosmetics, capes, animations, performance and quality-of-life.
- Persist module enabled state, settings and keybinds to a per-profile config file.
- Add Vanilla injection and separate Forge/NeoForge/Quilt adapters.
- Publish version-family adapters and validate compatibility against third-party mods.
