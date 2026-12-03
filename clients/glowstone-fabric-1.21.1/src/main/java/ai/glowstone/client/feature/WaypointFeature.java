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

/** Renders saved waypoint labels in their matching dimension. */
public final class WaypointFeature extends ClientModule {
    private final Setting<Boolean> showDistance = new Setting<Boolean>(
        "show_distance", "Show distance", "Displays the distance in blocks beneath each waypoint name.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Integer> renderDistance = new Setting<Integer>(
        "render_distance", "Render distance", "Maximum waypoint label distance in blocks.",
        256, SettingCodecs.INTEGER, value -> value >= 32 && value <= 512
    );

    public WaypointFeature() {
        super("waypoints", "Waypoints",
            "Shows world markers and synchronizes them to Xaero's Minimap when it is installed.",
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
            double maxDistanceSquared = (double) renderDistance.value() * renderDistance.value();
            for (WaypointManager.Waypoint waypoint : WaypointManager.all()) {
                if (!dimension.equals(waypoint.dimension())) continue;
                double distanceSquared = minecraft.player.distanceToSqr(
                    waypoint.x(), waypoint.y(), waypoint.z());
                if (distanceSquared > maxDistanceSquared) continue;

                String label = waypoint.name();
                if (showDistance.value()) {
                    label += "  ·  " + Math.round(Math.sqrt(distanceSquared)) + "m";
                }
                WorldLabelRenderer.draw(context,
                    new Vec3(waypoint.x() + 0.5, waypoint.y() + 1.6, waypoint.z() + 0.5),
                    "◆ " + label, 0xFFFFFFFF);
            }
        });
    }
}
