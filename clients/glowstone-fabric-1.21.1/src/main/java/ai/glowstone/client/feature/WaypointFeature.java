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

/** Renders dimension-aware waypoint labels with a small per-tick render cache. */
public final class WaypointFeature extends ClientModule {
    private final Setting<Boolean> showDistance = new Setting<Boolean>(
        "show_distance", "Show distance", "Displays the distance in blocks beneath each waypoint name.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Integer> renderDistance = new Setting<Integer>(
        "render_distance", "Render distance", "Maximum waypoint label distance in blocks.",
        256, SettingCodecs.INTEGER, value -> value >= 32 && value <= 512
    );

    private static final List<RenderWaypoint> RENDER_CACHE = new ArrayList<RenderWaypoint>(16);
    private static int cachedPlayerTick = Integer.MIN_VALUE;
    private static String cachedDimension = "";

    public WaypointFeature() {
        super("waypoints", "Waypoints",
            "Shows world markers and syncs them to Xaero's active waypoint set when installed.",
            FeatureCategory.VISUAL, true);
        registerSetting(showDistance);
        registerSetting(renderDistance);
    }

    @Override
    protected void onInitialize() {
        WorldRenderEvents.AFTER_ENTITIES.register(context -> {
            if (!isEnabled() || context.world() == null) return;
            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui) return;

            String dimension = context.world().dimension().location().toString();
            int playerTick = minecraft.player.tickCount;
            if (cachedPlayerTick != playerTick || !dimension.equals(cachedDimension)) {
                refreshRenderCache(minecraft, dimension);
                cachedPlayerTick = playerTick;
                cachedDimension = dimension;
            }

            for (int i = 0; i < RENDER_CACHE.size(); i++) {
                RenderWaypoint waypoint = RENDER_CACHE.get(i);
                WorldLabelRenderer.draw(context, waypoint.position, waypoint.label,
                    0xFFFFFFFF, waypoint.textWidth);
            }
        });
    }

    private void refreshRenderCache(Minecraft minecraft, String dimension) {
        RENDER_CACHE.clear();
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
            RENDER_CACHE.add(new RenderWaypoint(
                new Vec3(waypoint.x() + 0.5, waypoint.y() + 1.6, waypoint.z() + 0.5),
                label,
                minecraft.font.width(label)
            ));
        }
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
}
