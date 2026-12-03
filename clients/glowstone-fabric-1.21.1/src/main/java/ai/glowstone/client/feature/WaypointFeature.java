package ai.glowstone.client.feature;

import ai.glowstone.client.hud.WorldLabelRenderer;
import ai.glowstone.client.waypoint.WaypointManager;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.WorldRenderEvents;
import net.minecraft.client.Minecraft;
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
        registerSetting(renderDistance);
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
