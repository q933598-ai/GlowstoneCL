package ai.glowstone.client.feature;

import ai.glowstone.client.hud.WorldLabelRenderer;
import ai.glowstone.client.waypoint.WaypointManager;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.WorldRenderEvents;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.phys.Vec3;

import java.util.ArrayList;
import java.util.List;

/** World-space waypoint markers with a readable name, distance and custom color. */
public final class WaypointFeature extends ClientModule {
    private final Setting<Boolean> showDistance = new Setting<Boolean>(
        "show_distance", "Show distance",
        "Displays the distance in blocks beneath each world waypoint label.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Boolean> showBeam = new Setting<Boolean>(
        "show_beam", "Show waypoint beam",
        "Draws a slim, waypoint-colored beacon above each saved point.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Boolean> showHudIndicator = new Setting<Boolean>(
        "show_hud_indicator", "Show waypoint distance HUD",
        "Shows the nearest saved waypoint, direction and remaining distance on screen.",
        true, SettingCodecs.BOOLEAN
    );
    private static WaypointFeature instance;

    private final Setting<Integer> renderDistance = new Setting<Integer>(
        "render_distance", "World marker distance",
        "Maximum distance for world waypoint markers.",
        4096, SettingCodecs.INTEGER, value -> value >= 64 && value <= 4096
    );

    private final List<RenderWaypoint> worldRenderCache = new ArrayList<RenderWaypoint>(16);
    private int cachedPlayerTick = Integer.MIN_VALUE;
    private int cachedRenderDistance = -1;
    private boolean cachedShowDistance;
    private boolean cachedShowBeam;
    private String cachedDimension = "";

    public WaypointFeature() {
        super("waypoints", "Waypoints",
            "Shows saved points in the world with colored markers, names and distances.",
            FeatureCategory.VISUAL, true);
        registerSetting(showDistance);
        registerSetting(showBeam);
        registerSetting(showHudIndicator);
        registerSetting(renderDistance);
        instance = this;
    }

    /** Draws a compact, camera-relative card for the closest waypoint in this dimension. */
    public static void renderHudIndicator(GuiGraphics graphics) {
        WaypointFeature feature = instance;
        if (feature == null || !feature.isEnabled() || !feature.showHudIndicator.value()) return;

        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.player == null || minecraft.level == null
            || minecraft.options.hideGui || minecraft.screen != null) return;

        String dimension = minecraft.level.dimension().location().toString();
        WaypointManager.Waypoint nearest = null;
        double nearestDistance = Double.MAX_VALUE;
        double nearestDx = 0.0;
        double nearestDy = 0.0;
        double nearestDz = 0.0;
        for (WaypointManager.Waypoint waypoint : WaypointManager.all()) {
            if (!dimension.equals(waypoint.dimension())) continue;
            double dx = waypoint.x() + 0.5 - minecraft.player.getX();
            double dy = waypoint.y() - minecraft.player.getY();
            double dz = waypoint.z() + 0.5 - minecraft.player.getZ();
            double distance = Math.sqrt(dx * dx + dy * dy + dz * dz);
            if (distance < nearestDistance) {
                nearest = waypoint;
                nearestDistance = distance;
                nearestDx = dx;
                nearestDy = dy;
                nearestDz = dz;
            }
        }
        if (nearest == null) return;

        double yaw = Math.toRadians(minecraft.player.getYRot());
        double forwardX = -Math.sin(yaw);
        double forwardZ = Math.cos(yaw);
        double dot = nearestDx * forwardX + nearestDz * forwardZ;
        double cross = forwardX * nearestDz - forwardZ * nearestDx;
        double relativeAngle = Math.atan2(-cross, dot);
        int sector = Math.floorMod((int) Math.round(relativeAngle / (Math.PI / 4.0)), 8);
        String[] arrows = {"↑", "↗", "→", "↘", "↓", "↙", "←", "↖"};
        String distance = Math.round(nearestDistance) + "m";
        String height = Math.abs(nearestDy) < 2.0 ? "" : (nearestDy > 0 ? "  ↑" : "  ↓");

        int cardWidth = 204;
        int cardHeight = 28;
        int x = (minecraft.getWindow().getGuiScaledWidth() - cardWidth) / 2;
        int y = 8;
        int color = nearest.color();
        graphics.fill(x, y, x + cardWidth, y + cardHeight, 0xD0101721);
        graphics.fill(x, y, x + 3, y + cardHeight, color);
        graphics.renderOutline(x, y, cardWidth, cardHeight, color);
        graphics.drawCenteredString(minecraft.font, arrows[sector], x + 17, y + 10, color);
        graphics.drawString(minecraft.font,
            fitHudName(nearest.name(), minecraft, cardWidth - 88), x + 31, y + 6, 0xFFF0F3F8, true);
        graphics.drawString(minecraft.font, height + distance,
            x + cardWidth - minecraft.font.width(height + distance) - 8,
            y + 10, color, true);
    }

    private static String fitHudName(String value, Minecraft minecraft, int maxWidth) {
        String result = value;
        while (!result.isEmpty() && minecraft.font.width(result) > maxWidth) {
            result = result.substring(0, result.length() - 1);
        }
        return result.length() < value.length() ? result + "…" : result;
    }

    @Override
    protected void onInitialize() {
        WorldRenderEvents.AFTER_ENTITIES.register(context -> {
            if (!isEnabled() || context.world() == null) return;

            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui) return;

            refreshWorldRenderCache(minecraft, context.world().dimension().location().toString());
            for (RenderWaypoint waypoint : worldRenderCache) {
                if (showBeam.value()) {
                    WorldLabelRenderer.drawWaypointBeam(context, waypoint.position, waypoint.color);
                }
                WorldLabelRenderer.draw(
                    context, waypoint.labelPosition, waypoint.label,
                    waypoint.color, waypoint.textWidth, waypoint.labelScale
                );
            }
        });
    }

    private void refreshWorldRenderCache(Minecraft minecraft, String dimension) {
        int playerTick = minecraft.player.tickCount;
        int maximumDistance = renderDistance.value();
        boolean includeDistance = showDistance.value();
        boolean includeBeam = showBeam.value();
        if (cachedPlayerTick == playerTick
            && maximumDistance == cachedRenderDistance
            && includeDistance == cachedShowDistance
            && includeBeam == cachedShowBeam
            && dimension.equals(cachedDimension)) {
            return;
        }

        worldRenderCache.clear();
        double maximumSquared = (double) maximumDistance * maximumDistance;
        for (WaypointManager.Waypoint waypoint : WaypointManager.all()) {
            if (!dimension.equals(waypoint.dimension())) continue;

            double distanceSquared = minecraft.player.distanceToSqr(
                waypoint.x(), waypoint.y(), waypoint.z());
            if (distanceSquared > maximumSquared) continue;

            double distance = Math.sqrt(distanceSquared);
            String label = "◆ " + waypoint.name();
            if (includeDistance) {
                label += "  ·  " + Math.round(distance) + "m";
            }
            Vec3 center = new Vec3(waypoint.x() + 0.5, waypoint.y(), waypoint.z() + 0.5);
            // Compensate for perspective at long range without making nearby labels oversized.
            float labelScale = (float) Math.min(0.24, 0.035 + distance * 0.00005);
            worldRenderCache.add(new RenderWaypoint(
                center,
                center.add(0.0, 2.7, 0.0),
                label,
                minecraft.font.width(label),
                waypoint.color(),
                labelScale
            ));
        }

        cachedPlayerTick = playerTick;
        cachedRenderDistance = maximumDistance;
        cachedShowDistance = includeDistance;
        cachedShowBeam = includeBeam;
        cachedDimension = dimension;
    }

    private static final class RenderWaypoint {
        private final Vec3 position;
        private final Vec3 labelPosition;
        private final String label;
        private final int textWidth;
        private final int color;
        private final float labelScale;

        private RenderWaypoint(
            Vec3 position, Vec3 labelPosition, String label,
            int textWidth, int color, float labelScale
        ) {
            this.position = position;
            this.labelPosition = labelPosition;
            this.label = label;
            this.textWidth = textWidth;
            this.color = color;
            this.labelScale = labelScale;
        }
    }
}
