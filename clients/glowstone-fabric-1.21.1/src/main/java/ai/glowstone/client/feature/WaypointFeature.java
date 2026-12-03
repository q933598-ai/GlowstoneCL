package ai.glowstone.client.feature;

import ai.glowstone.client.hud.WorldLabelRenderer;
import ai.glowstone.client.waypoint.WaypointManager;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import com.mojang.math.Axis;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.fabricmc.fabric.api.client.rendering.v1.WorldRenderEvents;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.phys.Vec3;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;

/**
 * Glowstone's own waypoint radar. It deliberately does not depend on Xaero or
 * render terrain tiles: it displays the player, compass, and saved waypoints.
 */
public final class WaypointFeature extends ClientModule {
    private static final int MAP_SIZE = 112;
    private static final int PANEL_X = 8;
    private static final int PANEL_Y = 64;
    private static final int PANEL_WIDTH = MAP_SIZE + 16;
    private static final int PANEL_HEIGHT = MAP_SIZE + 42;

    private static final int COLOR_PANEL = 0xC90B1119;
    private static final int COLOR_MAP = 0xB20E1722;
    private static final int COLOR_GRID = 0x3D8292A8;
    private static final int COLOR_ACCENT = 0xFFFFC56E;
    private static final int COLOR_TEXT = 0xFFE7ECF2;

    private final Setting<Boolean> showDistance = new Setting<Boolean>(
        "show_distance", "Show distance",
        "Displays the distance in blocks beneath each world waypoint label.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Integer> renderDistance = new Setting<Integer>(
        "render_distance", "World label distance",
        "Maximum distance for floating waypoint labels in the world.",
        256, SettingCodecs.INTEGER, value -> value >= 32 && value <= 512
    );
    private final Setting<Boolean> showMinimap = new Setting<Boolean>(
        "show_minimap", "Show waypoint minimap",
        "Displays a small Glowstone map with your position and saved waypoints.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Integer> minimapRange = new Setting<Integer>(
        "minimap_range", "Minimap range",
        "Maximum horizontal distance displayed by the waypoint minimap.",
        256, SettingCodecs.INTEGER, value -> value >= 64 && value <= 1024
    );

    private final List<RenderWaypoint> worldRenderCache = new ArrayList<RenderWaypoint>(16);
    private final List<MiniMapMarker> minimapCache = new ArrayList<MiniMapMarker>(32);
    private int cachedPlayerTick = Integer.MIN_VALUE;
    private String cachedDimension = "";
    private int cachedMinimapRange = -1;

    public WaypointFeature() {
        super("waypoints", "Waypoints",
            "Shows saved world markers and a built-in waypoint-only minimap.",
            FeatureCategory.VISUAL, true);
        registerSetting(showDistance);
        registerSetting(renderDistance);
        registerSetting(showMinimap);
        registerSetting(minimapRange);
    }

    @Override
    protected void onInitialize() {
        WorldRenderEvents.AFTER_ENTITIES.register(context -> {
            if (!isEnabled() || context.world() == null) return;

            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui) return;

            String dimension = context.world().dimension().location().toString();
            refreshCachesIfNeeded(minecraft, dimension);

            for (int index = 0; index < worldRenderCache.size(); index++) {
                RenderWaypoint waypoint = worldRenderCache.get(index);
                WorldLabelRenderer.draw(
                    context, waypoint.position, waypoint.label, COLOR_TEXT, waypoint.textWidth
                );
            }
        });

        HudRenderCallback.EVENT.register((graphics, tickCounter) -> renderMinimap(graphics));
    }

    private void refreshCachesIfNeeded(Minecraft minecraft, String dimension) {
        int playerTick = minecraft.player.tickCount;
        int range = minimapRange.value();
        if (cachedPlayerTick == playerTick
            && dimension.equals(cachedDimension)
            && range == cachedMinimapRange) {
            return;
        }

        refreshWorldRenderCache(minecraft, dimension);
        refreshMinimapCache(minecraft, dimension, range);

        cachedPlayerTick = playerTick;
        cachedDimension = dimension;
        cachedMinimapRange = range;
    }

    private void refreshWorldRenderCache(Minecraft minecraft, String dimension) {
        worldRenderCache.clear();
        double maximum = (double) renderDistance.value() * renderDistance.value();

        for (WaypointManager.Waypoint waypoint : WaypointManager.all()) {
            if (!dimension.equals(waypoint.dimension())) continue;

            double distanceSquared = minecraft.player.distanceToSqr(
                waypoint.x(), waypoint.y(), waypoint.z());
            if (distanceSquared > maximum) continue;

            String label = "◆ " + waypoint.name();
            if (showDistance.value()) {
                label += "  ·  " + Math.round(Math.sqrt(distanceSquared)) + "m";
            }

            worldRenderCache.add(new RenderWaypoint(
                new Vec3(waypoint.x() + 0.5, waypoint.y() + 1.6, waypoint.z() + 0.5),
                label,
                minecraft.font.width(label)
            ));
        }
    }

    private void refreshMinimapCache(Minecraft minecraft, String dimension, int range) {
        minimapCache.clear();

        double rangeSquared = (double) range * range;
        double pixelsPerBlock = (MAP_SIZE / 2.0 - 8.0) / range;
        double playerX = minecraft.player.getX();
        double playerZ = minecraft.player.getZ();

        for (WaypointManager.Waypoint waypoint : WaypointManager.all()) {
            if (!dimension.equals(waypoint.dimension())) continue;

            double dx = waypoint.x() + 0.5 - playerX;
            double dz = waypoint.z() + 0.5 - playerZ;
            double distanceSquared = dx * dx + dz * dz;
            if (distanceSquared > rangeSquared) continue;

            String label = fitMapLabel(waypoint.name(), minecraft.font, 54);
            minimapCache.add(new MiniMapMarker(
                dx * pixelsPerBlock,
                dz * pixelsPerBlock,
                label,
                minecraft.font.width(label),
                (int) Math.round(Math.sqrt(distanceSquared))
            ));
        }

        minimapCache.sort(Comparator.comparingInt(marker -> marker.distance));
    }

    private void renderMinimap(GuiGraphics graphics) {
        if (!isEnabled() || !showMinimap.value()) return;

        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.player == null || minecraft.options.hideGui) return;

        String dimension = minecraft.level == null
            ? ""
            : minecraft.level.dimension().location().toString();
        refreshCachesIfNeeded(minecraft, dimension);

        int panelRight = PANEL_X + PANEL_WIDTH;
        int panelBottom = PANEL_Y + PANEL_HEIGHT;
        int mapX = PANEL_X + 8;
        int mapY = PANEL_Y + 23;
        int centerX = mapX + MAP_SIZE / 2;
        int centerY = mapY + MAP_SIZE / 2;

        graphics.fill(PANEL_X, PANEL_Y, panelRight, panelBottom, COLOR_PANEL);
        graphics.fill(PANEL_X, PANEL_Y, panelRight, PANEL_Y + 2, COLOR_ACCENT);
        graphics.renderOutline(PANEL_X, PANEL_Y, PANEL_WIDTH, PANEL_HEIGHT, 0xB95D6C7D);

        graphics.drawString(minecraft.font, "GLOWSTONE", PANEL_X + 7, PANEL_Y + 7,
            COLOR_ACCENT, true);
        String count = Integer.toString(minimapCache.size());
        graphics.drawString(minecraft.font, count,
            panelRight - minecraft.font.width(count) - 7, PANEL_Y + 7, 0xFF9EADBF, true);

        graphics.fill(mapX, mapY, mapX + MAP_SIZE, mapY + MAP_SIZE, COLOR_MAP);
        graphics.renderOutline(mapX, mapY, MAP_SIZE, MAP_SIZE, 0xAA65778C);

        // A quiet coordinate grid; no terrain sampling, chunk lookups, or image tiles.
        for (int line = 1; line <= 3; line++) {
            int offset = MAP_SIZE * line / 4;
            graphics.fill(mapX + offset, mapY + 2, mapX + offset + 1,
                mapY + MAP_SIZE - 2, COLOR_GRID);
            graphics.fill(mapX + 2, mapY + offset, mapX + MAP_SIZE - 2,
                mapY + offset + 1, COLOR_GRID);
        }

        graphics.drawCenteredString(minecraft.font, "N", centerX, mapY + 2, 0xFFB7C4D2);
        graphics.drawCenteredString(minecraft.font, "S", centerX, mapY + MAP_SIZE - 10, 0xFF7F8C9B);
        graphics.drawString(minecraft.font, "W", mapX + 3, centerY - 4, 0xFF7F8C9B);
        graphics.drawString(minecraft.font, "E", mapX + MAP_SIZE - 10, centerY - 4, 0xFF7F8C9B);

        // Waypoint dots and labels are clipped to the map frame.
        graphics.enableScissor(mapX + 3, mapY + 3, mapX + MAP_SIZE - 3, mapY + MAP_SIZE - 3);
        for (int index = 0; index < minimapCache.size(); index++) {
            MiniMapMarker marker = minimapCache.get(index);
            int markerX = centerX + (int) Math.round(marker.pixelX);
            int markerY = centerY + (int) Math.round(marker.pixelZ);

            graphics.fill(markerX - 4, markerY - 4, markerX + 5, markerY + 5, 0xE00A0D12);
            graphics.fill(markerX - 2, markerY - 2, markerX + 3, markerY + 3, COLOR_ACCENT);

            // Keep the map readable when many markers are close together.
            if (index < 3) {
                int labelX = markerX + 6;
                if (labelX + marker.textWidth > mapX + MAP_SIZE - 3) {
                    labelX = markerX - marker.textWidth - 6;
                }
                int labelY = markerY - 4;
                graphics.fill(labelX - 2, labelY - 2,
                    labelX + marker.textWidth + 2, labelY + minecraft.font.lineHeight + 1,
                    0xC90A0D12);
                graphics.drawString(minecraft.font, marker.label, labelX, labelY,
                    0xFFFFDFA0, true);
            }
        }
        graphics.disableScissor();

        // The player arrow is rotated; the map itself remains north-up.
        graphics.fill(centerX - 5, centerY - 5, centerX + 6, centerY + 6, 0xD8000000);
        graphics.pose().pushPose();
        graphics.pose().translate(centerX, centerY, 0.0F);
        graphics.pose().mulPose(Axis.ZP.rotationDegrees(180.0F + minecraft.player.getYRot()));
        graphics.drawCenteredString(minecraft.font, "▲", 0, -5, 0xFFFFFFFF);
        graphics.pose().popPose();

        String rangeText = minimapRange.value() + " BLOCKS";
        graphics.drawString(minecraft.font, rangeText,
            PANEL_X + 7, panelBottom - 11, 0xFF9EADBF, true);
        graphics.drawString(minecraft.font, "NORTH UP",
            panelRight - minecraft.font.width("NORTH UP") - 7,
            panelBottom - 11, 0xFF748397, true);

        if (minimapCache.isEmpty()) {
            String empty = "NO WAYPOINTS IN RANGE";
            graphics.drawCenteredString(minecraft.font, empty, centerX, centerY + 16, 0xFF9EADBF);
        }
    }

    private static String fitMapLabel(String value, Font font, int maximumWidth) {
        String fitted = value;
        while (!fitted.isEmpty() && font.width(fitted) > maximumWidth) {
            fitted = fitted.substring(0, fitted.length() - 1);
        }
        if (fitted.length() < value.length() && fitted.length() > 1) {
            fitted = fitted.substring(0, fitted.length() - 1) + "…";
        }
        return fitted;
    }

    private static final class RenderWaypoint {
        private final Vec3 position;
        private final String label;
        private final int textWidth;

        private RenderWaypoint(Vec3 position, String label, int textWidth) {
            this.position = position;
            this.label = label;
            this.textWidth = textWidth;
        }
    }

    private static final class MiniMapMarker {
        private final double pixelX;
        private final double pixelZ;
        private final String label;
        private final int textWidth;
        private final int distance;

        private MiniMapMarker(double pixelX, double pixelZ, String label, int textWidth, int distance) {
            this.pixelX = pixelX;
            this.pixelZ = pixelZ;
            this.label = label;
            this.textWidth = textWidth;
            this.distance = distance;
        }
    }
}
