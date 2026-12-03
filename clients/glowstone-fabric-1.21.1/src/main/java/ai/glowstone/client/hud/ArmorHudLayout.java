package ai.glowstone.client.hud;

import net.minecraft.client.Minecraft;
import net.minecraft.world.entity.EquipmentSlot;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.EnumMap;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import java.util.Properties;

/** Shared, resolution-aware layout for every movable Glowstone HUD element. */
public final class ArmorHudLayout {
    public static final int CELL_SIZE = 20;
    private static final EquipmentSlot[] ORDER = {
        EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET
    };
    private static final Map<String, int[]> POSITIONS = new HashMap<String, int[]>();
    private static boolean loaded;
    private static int referenceWidth = -1;
    private static int referenceHeight = -1;

    private ArmorHudLayout() { }

    /** Rescales saved pixel positions when GUI scale, fullscreen or resolution changes. */
    public static synchronized void syncViewport(int screenWidth, int screenHeight) {
        load();
        if (screenWidth <= 0 || screenHeight <= 0) return;
        if (referenceWidth <= 0 || referenceHeight <= 0) {
            referenceWidth = screenWidth;
            referenceHeight = screenHeight;
            saveInternal();
            return;
        }
        if (referenceWidth == screenWidth && referenceHeight == screenHeight) return;

        double scaleX = screenWidth / (double) referenceWidth;
        double scaleY = screenHeight / (double) referenceHeight;
        for (int[] position : POSITIONS.values()) {
            position[0] = (int) Math.round(position[0] * scaleX);
            position[1] = (int) Math.round(position[1] * scaleY);
        }
        referenceWidth = screenWidth;
        referenceHeight = screenHeight;
        saveInternal();
    }

    public static int x(EquipmentSlot slot, int screenWidth) {
        return x(key(slot), screenWidth - CELL_SIZE - 8, screenWidth, CELL_SIZE);
    }

    public static int y(EquipmentSlot slot, int screenHeight) {
        return y(key(slot), 8 + orderOf(slot) * 22, screenHeight, CELL_SIZE);
    }

    public static int x(String id, int defaultX, int screenWidth, int elementWidth) {
        load();
        int[] position = POSITIONS.get(id);
        int value = position == null ? defaultX : position[0];
        return clamp(value, 0, Math.max(0, screenWidth - elementWidth));
    }

    public static int y(String id, int defaultY, int screenHeight, int elementHeight) {
        load();
        int[] position = POSITIONS.get(id);
        int value = position == null ? defaultY : position[1];
        return clamp(value, 0, Math.max(0, screenHeight - elementHeight));
    }

    public static void move(EquipmentSlot slot, int x, int y, int sw, int sh) {
        move(key(slot), x, y, sw, sh, CELL_SIZE, CELL_SIZE);
    }

    public static synchronized void move(
        String id, int x, int y, int screenWidth, int screenHeight, int elementWidth, int elementHeight
    ) {
        syncViewport(screenWidth, screenHeight);
        POSITIONS.put(id, new int[] {
            clamp(x, 0, Math.max(0, screenWidth - elementWidth)),
            clamp(y, 0, Math.max(0, screenHeight - elementHeight))
        });
    }

    /** Restores every widget to its built-in default position. */
    public static synchronized void resetAll(int screenWidth, int screenHeight) {
        load();
        POSITIONS.clear();
        referenceWidth = Math.max(1, screenWidth);
        referenceHeight = Math.max(1, screenHeight);
        saveInternal();
    }

    public static synchronized void save() {
        load();
        saveInternal();
    }

    private static void saveInternal() {
        Path file = configFile();
        try {
            Files.createDirectories(file.getParent());
            Properties properties = new Properties();
            if (referenceWidth > 0) properties.setProperty("viewport.width", Integer.toString(referenceWidth));
            if (referenceHeight > 0) properties.setProperty("viewport.height", Integer.toString(referenceHeight));
            for (Map.Entry<String, int[]> entry : POSITIONS.entrySet()) {
                properties.setProperty(entry.getKey() + ".x", Integer.toString(entry.getValue()[0]));
                properties.setProperty(entry.getKey() + ".y", Integer.toString(entry.getValue()[1]));
            }

            Path temporary = file.resolveSibling(file.getFileName().toString() + ".tmp");
            try (OutputStream output = Files.newOutputStream(temporary)) {
                properties.store(output, "Glowstone HUD layout");
            }
            try {
                Files.move(temporary, file, StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
            } catch (java.nio.file.AtomicMoveNotSupportedException ignored) {
                Files.move(temporary, file, StandardCopyOption.REPLACE_EXISTING);
            }
        } catch (IOException error) {
            java.util.logging.Logger.getLogger("Glowstone").warning(
                "Could not save HUD layout: " + error.getMessage());
        }
    }

    private static void load() {
        if (loaded) return;
        loaded = true;
        Path file = configFile();
        if (!Files.isRegularFile(file)) return;

        Properties properties = new Properties();
        try (InputStream input = Files.newInputStream(file)) {
            properties.load(input);
            for (String property : properties.stringPropertyNames()) {
                if (!property.endsWith(".x")) continue;
                String id = property.substring(0, property.length() - 2);
                String y = properties.getProperty(id + ".y");
                if (y == null) continue;
                try {
                    POSITIONS.put(id, new int[] {
                        Integer.parseInt(properties.getProperty(property)),
                        Integer.parseInt(y)
                    });
                } catch (NumberFormatException ignored) {
                    // Ignore a malformed widget position and use its default.
                }
            }

            referenceWidth = parseDimension(properties.getProperty("viewport.width"));
            referenceHeight = parseDimension(properties.getProperty("viewport.height"));
            // Older builds stored GUI-scaled pixels but not the viewport size.
            // Treat those coordinates as belonging to the current GUI viewport,
            // then persist the dimensions so subsequent fullscreen/scale changes
            // can be handled proportionally.
            if (!POSITIONS.isEmpty() && (referenceWidth <= 0 || referenceHeight <= 0)) {
                Minecraft minecraft = Minecraft.getInstance();
                referenceWidth = minecraft.getWindow().getGuiScaledWidth();
                referenceHeight = minecraft.getWindow().getGuiScaledHeight();
            }
        } catch (IOException error) {
            java.util.logging.Logger.getLogger("Glowstone").warning(
                "Could not load HUD layout: " + error.getMessage());
        }
    }

    private static int parseDimension(String value) {
        try {
            return value == null ? -1 : Integer.parseInt(value);
        } catch (NumberFormatException ignored) {
            return -1;
        }
    }

    private static Path configFile() {
        return Minecraft.getInstance().gameDirectory.toPath().resolve("config").resolve("glowstone-hud.properties");
    }

    private static String key(EquipmentSlot slot) {
        return slot.name().toLowerCase(Locale.ROOT);
    }

    private static int orderOf(EquipmentSlot slot) {
        for (int i = 0; i < ORDER.length; i++) if (ORDER[i] == slot) return i;
        return 0;
    }

    private static int clamp(int value, int min, int max) {
        return Math.max(min, Math.min(max, value));
    }
}
