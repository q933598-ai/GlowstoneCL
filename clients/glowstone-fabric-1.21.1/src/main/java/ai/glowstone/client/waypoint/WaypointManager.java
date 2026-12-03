package ai.glowstone.client.waypoint;

import net.minecraft.client.Minecraft;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Properties;

/** Local, dimension-aware waypoint storage for the active Minecraft instance. */
public final class WaypointManager {
    private static final int MAX_WAYPOINTS = 100;
    private static final int DEFAULT_COLOR = 0xFFFFD166;
    private static final int[] COLORS = {
        0xFFFF626B, 0xFFFFA45B, 0xFFFFD166, 0xFF62D49A,
        0xFF55DDE0, 0xFF69A7FF, 0xFFB58AFF, 0xFFFF83C3
    };
    private static final String[] COLOR_NAMES = {
        "Red", "Orange", "Gold", "Green", "Cyan", "Blue", "Purple", "Pink"
    };

    private static final List<Waypoint> WAYPOINTS = new ArrayList<Waypoint>();
    private static boolean loaded;

    private WaypointManager() {
    }

    public static int colorCount() {
        return COLORS.length;
    }

    public static int colorValue(int index) {
        return COLORS[Math.max(0, Math.min(COLORS.length - 1, index))];
    }

    public static String colorName(int index) {
        return COLOR_NAMES[Math.max(0, Math.min(COLOR_NAMES.length - 1, index))];
    }

    public static synchronized List<Waypoint> all() {
        load();
        return Collections.unmodifiableList(new ArrayList<Waypoint>(WAYPOINTS));
    }

    public static synchronized Waypoint add(String name, String dimension, double x, double y, double z) {
        return add(name, dimension, x, y, z, DEFAULT_COLOR);
    }

    public static synchronized Waypoint add(
        String name, String dimension, double x, double y, double z, int color
    ) {
        load();
        if (WAYPOINTS.size() >= MAX_WAYPOINTS) return null;

        String safeName = name == null ? "" : name.trim();
        if (safeName.isEmpty()) safeName = nextDefaultName();
        if (safeName.length() > 32) safeName = safeName.substring(0, 32);

        String safeDimension = dimension == null || dimension.trim().isEmpty()
            ? "minecraft:overworld" : dimension.trim();
        Waypoint waypoint = new Waypoint(safeName, safeDimension, x, y, z, color);
        WAYPOINTS.add(waypoint);
        save();
        return waypoint;
    }

    public static synchronized String nextDefaultName() {
        load();
        int number = 1;
        while (true) {
            String candidate = "Waypoint " + number;
            boolean found = false;
            for (Waypoint waypoint : WAYPOINTS) {
                if (waypoint.name.equalsIgnoreCase(candidate)) {
                    found = true;
                    break;
                }
            }
            if (!found) return candidate;
            number++;
        }
    }

    public static synchronized void remove(int index) {
        load();
        if (index >= 0 && index < WAYPOINTS.size()) {
            WAYPOINTS.remove(index);
            save();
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
            int count = Math.max(0, Math.min(MAX_WAYPOINTS,
                Integer.parseInt(properties.getProperty("count", "0"))));
            for (int index = 0; index < count; index++) {
                String prefix = "waypoint." + index + ".";
                String name = properties.getProperty(prefix + "name");
                String dimension = properties.getProperty(prefix + "dimension");
                if (name == null || dimension == null) continue;
                try {
                    double x = Double.parseDouble(properties.getProperty(prefix + "x", "0"));
                    double y = Double.parseDouble(properties.getProperty(prefix + "y", "0"));
                    double z = Double.parseDouble(properties.getProperty(prefix + "z", "0"));
                    int color = DEFAULT_COLOR;
                    String encodedColor = properties.getProperty(prefix + "color");
                    if (encodedColor != null) {
                        try {
                            color = (int) Long.parseLong(encodedColor, 16);
                        } catch (NumberFormatException ignored) {
                            // Keep the default color for an older or damaged entry.
                        }
                    }
                    WAYPOINTS.add(new Waypoint(name, dimension, x, y, z, color));
                } catch (NumberFormatException ignored) {
                    // Ignore a damaged entry without losing the remaining waypoints.
                }
            }
        } catch (IOException | NumberFormatException error) {
            java.util.logging.Logger.getLogger("Glowstone")
                .warning("Could not load waypoints: " + error.getMessage());
        }
    }

    private static void save() {
        Path file = configFile();
        try {
            Path parent = file.getParent();
            if (parent != null) Files.createDirectories(parent);
            Properties properties = new Properties();
            properties.setProperty("count", Integer.toString(WAYPOINTS.size()));
            for (int index = 0; index < WAYPOINTS.size(); index++) {
                Waypoint waypoint = WAYPOINTS.get(index);
                String prefix = "waypoint." + index + ".";
                properties.setProperty(prefix + "name", waypoint.name);
                properties.setProperty(prefix + "dimension", waypoint.dimension);
                properties.setProperty(prefix + "x", Double.toString(waypoint.x));
                properties.setProperty(prefix + "y", Double.toString(waypoint.y));
                properties.setProperty(prefix + "z", Double.toString(waypoint.z));
                properties.setProperty(prefix + "color", Integer.toHexString(waypoint.color));
            }
            Path temporary = file.resolveSibling(file.getFileName().toString() + ".tmp");
            try (OutputStream output = Files.newOutputStream(temporary)) {
                properties.store(output, "Glowstone waypoints");
            }
            try {
                Files.move(temporary, file, java.nio.file.StandardCopyOption.REPLACE_EXISTING,
                    java.nio.file.StandardCopyOption.ATOMIC_MOVE);
            } catch (java.nio.file.AtomicMoveNotSupportedException ignored) {
                Files.move(temporary, file, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
            }
        } catch (IOException error) {
            java.util.logging.Logger.getLogger("Glowstone")
                .warning("Could not save waypoints: " + error.getMessage());
        }
    }

    private static Path configFile() {
        return Minecraft.getInstance().gameDirectory.toPath()
            .resolve("config").resolve("glowstone-waypoints.properties");
    }

    public static final class Waypoint {
        private final String name;
        private final String dimension;
        private final double x;
        private final double y;
        private final double z;
        private final int color;

        private Waypoint(String name, String dimension, double x, double y, double z, int color) {
            this.name = name;
            this.dimension = dimension;
            this.x = x;
            this.y = y;
            this.z = z;
            this.color = color;
        }

        public String name() { return name; }
        public String dimension() { return dimension; }
        public double x() { return x; }
        public double y() { return y; }
        public double z() { return z; }
        public int color() { return color; }
    }
}
