package ai.glowstone.client.hud;

import net.minecraft.client.Minecraft;
import net.minecraft.world.entity.EquipmentSlot;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.EnumMap;
import java.util.Locale;
import java.util.Map;
import java.util.Properties;

/** Per-slot HUD positions stored in the current Minecraft instance directory. */
public final class ArmorHudLayout {
    public static final int CELL_SIZE = 20;
    private static final EquipmentSlot[] ORDER = {
        EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET
    };
    private static final Map<EquipmentSlot, int[]> POSITIONS = new EnumMap<>(EquipmentSlot.class);
    private static boolean loaded;

    private ArmorHudLayout() { }

    public static int x(EquipmentSlot slot, int screenWidth) {
        load();
        int[] p = POSITIONS.get(slot);
        int value = p == null ? screenWidth - CELL_SIZE - 8 : p[0];
        return clamp(value, 0, Math.max(0, screenWidth - CELL_SIZE));
    }

    public static int y(EquipmentSlot slot, int screenHeight) {
        load();
        int[] p = POSITIONS.get(slot);
        int value = p == null ? 8 + orderOf(slot) * 22 : p[1];
        return clamp(value, 0, Math.max(0, screenHeight - CELL_SIZE));
    }

    public static void move(EquipmentSlot slot, int x, int y, int sw, int sh) {
        load();
        POSITIONS.put(slot, new int[] {
            clamp(x, 0, Math.max(0, sw - CELL_SIZE)),
            clamp(y, 0, Math.max(0, sh - CELL_SIZE))
        });
    }

    public static void save() {
        load();
        Path file = configFile();
        try {
            Files.createDirectories(file.getParent());
            Properties properties = new Properties();
            for (EquipmentSlot slot : ORDER) {
                int[] p = POSITIONS.get(slot);
                if (p != null) {
                    String prefix = key(slot);
                    properties.setProperty(prefix + ".x", Integer.toString(p[0]));
                    properties.setProperty(prefix + ".y", Integer.toString(p[1]));
                }
            }
            try (OutputStream output = Files.newOutputStream(file)) {
                properties.store(output, "Glowstone armor HUD layout");
            }
        } catch (IOException error) {
            java.util.logging.Logger.getLogger("Glowstone").warning(
                "Could not save armor HUD layout: " + error.getMessage());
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
            for (EquipmentSlot slot : ORDER) {
                String prefix = key(slot);
                String x = properties.getProperty(prefix + ".x");
                String y = properties.getProperty(prefix + ".y");
                if (x != null && y != null) {
                    try {
                        POSITIONS.put(slot, new int[] {Integer.parseInt(x), Integer.parseInt(y)});
                    } catch (NumberFormatException ignored) {
                        // Ignore a malformed position and use the default for this slot.
                    }
                }
            }
        } catch (IOException error) {
            java.util.logging.Logger.getLogger("Glowstone").warning(
                "Could not load armor HUD layout: " + error.getMessage());
        }
    }

    private static Path configFile() {
        return Minecraft.getInstance().gameDirectory.toPath().resolve("config").resolve("glowstone-hud.properties");
    }
    private static String key(EquipmentSlot slot) { return slot.name().toLowerCase(Locale.ROOT); }
    private static int orderOf(EquipmentSlot slot) {
        for (int i = 0; i < ORDER.length; i++) if (ORDER[i] == slot) return i;
        return 0;
    }
    private static int clamp(int value, int min, int max) {
        return Math.max(min, Math.min(max, value));
    }
}
