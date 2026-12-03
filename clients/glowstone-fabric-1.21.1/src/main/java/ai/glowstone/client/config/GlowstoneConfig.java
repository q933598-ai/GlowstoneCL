package ai.glowstone.client.config;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureRegistry;
import ai.glowstone.core.setting.Setting;

import net.minecraft.client.Minecraft;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Collections;
import java.util.Properties;
import java.util.logging.Logger;

/** Persists module enable states and typed settings in the active game directory. */
public final class GlowstoneConfig {
    private static final Logger LOGGER = Logger.getLogger("Glowstone");

    private GlowstoneConfig() {
    }

    public static synchronized void load(FeatureRegistry features) {
        Path file = configFile();
        if (!Files.isRegularFile(file)) return;

        Properties properties = new Properties();
        try (InputStream input = Files.newInputStream(file)) {
            properties.load(input);
        } catch (IOException error) {
            LOGGER.warning("Could not load Glowstone settings: " + error.getMessage());
            return;
        }

        for (ClientModule module : features.modules()) {
            String prefix = "module." + module.id() + ".";
            String enabled = properties.getProperty(prefix + "enabled");
            if ("true".equalsIgnoreCase(enabled) || "false".equalsIgnoreCase(enabled)) {
                module.setEnabled(Boolean.parseBoolean(enabled));
            }

            for (Setting<?> setting : module.settings().all()) {
                String encoded = properties.getProperty(prefix + "setting." + setting.id());
                if (encoded == null) continue;
                try {
                    module.settings().loadValues(Collections.singletonMap(setting.id(), encoded));
                } catch (RuntimeException error) {
                    LOGGER.warning("Ignoring invalid Glowstone setting "
                        + module.id() + "." + setting.id() + ": " + error.getMessage());
                }
            }
        }
        LOGGER.info("Loaded Glowstone module settings from " + file);
    }

    public static synchronized void save(FeatureRegistry features) {
        Path file = configFile();
        try {
            Files.createDirectories(file.getParent());
            Properties properties = new Properties();
            properties.setProperty("format", "1");

            for (ClientModule module : features.modules()) {
                String prefix = "module." + module.id() + ".";
                properties.setProperty(prefix + "enabled", Boolean.toString(module.isEnabled()));
                for (java.util.Map.Entry<String, String> setting : module.settings().encodeValues().entrySet()) {
                    properties.setProperty(prefix + "setting." + setting.getKey(), setting.getValue());
                }
            }

            Path temporary = file.resolveSibling(file.getFileName().toString() + ".tmp");
            try (OutputStream output = Files.newOutputStream(temporary)) {
                properties.store(output, "Glowstone Client settings");
            }
            try {
                Files.move(temporary, file, StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
            } catch (java.nio.file.AtomicMoveNotSupportedException ignored) {
                Files.move(temporary, file, StandardCopyOption.REPLACE_EXISTING);
            }
        } catch (IOException error) {
            LOGGER.warning("Could not save Glowstone settings: " + error.getMessage());
        }
    }

    private static Path configFile() {
        return Minecraft.getInstance().gameDirectory.toPath()
            .resolve("config").resolve("glowstone-client.properties");
    }
}
