package ai.glowstone.client.feature;

import ai.glowstone.client.hud.WorldLabelRenderer;
import ai.glowstone.client.waypoint.WaypointManager;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.minecraft.client.Minecraft;
import net.minecraft.network.chat.Component;
import net.minecraft.world.level.saveddata.maps.MapDecoration;
import net.minecraft.world.level.saveddata.maps.MapDecorationTypes;
import net.minecraft.world.level.saveddata.maps.MapItemSavedData;
import net.minecraft.world.phys.Vec3;

import net.fabricmc.fabric.api.client.rendering.v1.WorldRenderEvents;

import java.util.ArrayList;
import java.util.List;
import java.util.Optional;

/** Saved waypoints rendered in the world and as decorations on vanilla map items. */
public final class WaypointFeature extends ClientModule {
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

    private final List<RenderWaypoint> worldRenderCache = new ArrayList<RenderWaypoint>(16);
    private int cachedPlayerTick = Integer.MIN_VALUE;
    private int cachedRenderDistance = -1;
    private boolean cachedShowDistance;
    private String cachedDimension = "";

    public WaypointFeature() {
        super("waypoints", "Waypoints",
            "Shows saved world markers and adds them to ordinary Minecraft map items.",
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

            refreshWorldRenderCache(minecraft, context.world().dimension().location().toString());
            for (RenderWaypoint waypoint : worldRenderCache) {
                WorldLabelRenderer.draw(
                    context, waypoint.position, waypoint.label, COLOR_TEXT, waypoint.textWidth
                );
            }
        });
    }

    private void refreshWorldRenderCache(Minecraft minecraft, String dimension) {
        int playerTick = minecraft.player.tickCount;
        int maximumDistance = renderDistance.value();
        boolean includeDistance = showDistance.value();
        if (cachedPlayerTick == playerTick
            && maximumDistance == cachedRenderDistance
            && includeDistance == cachedShowDistance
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

            String label = "◆ " + waypoint.name();
            if (includeDistance) {
                label += "  ·  " + Math.round(Math.sqrt(distanceSquared)) + "m";
            }
            worldRenderCache.add(new RenderWaypoint(
                new Vec3(waypoint.x() + 0.5, waypoint.y() + 1.6, waypoint.z() + 0.5),
                label,
                minecraft.font.width(label)
            ));
        }

        cachedPlayerTick = playerTick;
        cachedRenderDistance = maximumDistance;
        cachedShowDistance = includeDistance;
        cachedDimension = dimension;
    }

    /**
     * Adds waypoint markers to the decorations of an ordinary vanilla map.
     * This is called by MapItemSavedDataMixin, so held maps and maps in item
     * frames both use Minecraft's own map renderer.
     */
    public static Iterable<MapDecoration> appendMapDecorations(
        MapItemSavedData mapData,
        Iterable<MapDecoration> vanillaDecorations
    ) {
        if (!ai.glowstone.client.GlowstoneClient.isModuleEnabled("waypoints")) {
            return vanillaDecorations;
        }

        List<MapDecoration> decorations = new ArrayList<MapDecoration>();
        if (vanillaDecorations != null) {
            for (MapDecoration decoration : vanillaDecorations) {
                decorations.add(decoration);
            }
        }

        String dimension = mapData.dimension.location().toString();
        int scale = Math.max(0, Math.min(4, mapData.scale));
        int blocksPerPixel = 1 << scale;

        for (WaypointManager.Waypoint waypoint : WaypointManager.all()) {
            if (!dimension.equals(waypoint.dimension())) continue;

            // Vanilla map decorations use coordinates in half-pixel units.
            int mapX = (int) Math.floor(
                ((waypoint.x() + 0.5 - mapData.centerX) / blocksPerPixel) * 2.0 + 0.5
            );
            int mapZ = (int) Math.floor(
                ((waypoint.z() + 0.5 - mapData.centerZ) / blocksPerPixel) * 2.0 + 0.5
            );
            if (mapX < -128 || mapX > 127 || mapZ < -128 || mapZ > 127) continue;

            decorations.add(new MapDecoration(
                MapDecorationTypes.RED_MARKER,
                (byte) mapX,
                (byte) mapZ,
                (byte) 0,
                Optional.of(Component.literal(waypoint.name()))
            ));
        }
        return decorations;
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
