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

/** Draws a persistent world beacon, ground marker and camera-facing name/distance label for each waypoint. */
public final class WaypointFeature extends ClientModule {
    private final Setting<Boolean> showDistance = new Setting<Boolean>(
        "show_distance", "Show distance",
        "Displays the live distance in meters on every waypoint billboard.",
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
            "Shows a floating name-and-distance billboard above every saved point in the world.",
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
                // The colored ground marker remains visible even when the vertical beam is disabled.
                WorldLabelRenderer.drawWaypointMarker(context, waypoint.position, waypoint.color);
                if (showBeam.value()) {
                    WorldLabelRenderer.drawWaypointBeam(context, waypoint.position, waypoint.color);
                }
                WorldLabelRenderer.drawWaypointBillboard(
                    context,
                    waypoint.labelPosition,
                    waypoint.name,
                    waypoint.distance,
                    waypoint.color,
                    waypoint.labelScale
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

            double dx = waypoint.x() + 0.5 - minecraft.player.getX();
            double dy = waypoint.y() - minecraft.player.getY();
            double dz = waypoint.z() + 0.5 - minecraft.player.getZ();
            double distanceSquared = dx * dx + dy * dy + dz * dz;
            if (distanceSquared > maximumSquared) continue;

            double distance = Math.sqrt(distanceSquared);
            String distanceText = includeDistance ? Math.round(distance) + "m" : "";
            Vec3 center = new Vec3(waypoint.x() + 0.5, waypoint.y(), waypoint.z() + 0.5);
            // Scale with distance to keep the floating label readable at both near and far ranges.
            float labelScale = (float) Math.min(0.095, 0.020 + distance * 0.000018);
            worldRenderCache.add(new RenderWaypoint(
                center,
                center.add(0.0, 3.1, 0.0),
                waypoint.name(),
                distanceText,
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
        private final String name;
        private final String distance;
        private final int color;
        private final float labelScale;

        private RenderWaypoint(
            Vec3 position, Vec3 labelPosition, String name,
            String distance, int color, float labelScale
        ) {
            this.position = position;
            this.labelPosition = labelPosition;
            this.name = name;
            this.distance = distance;
            this.color = color;
            this.labelScale = labelScale;
        }
    }
}
