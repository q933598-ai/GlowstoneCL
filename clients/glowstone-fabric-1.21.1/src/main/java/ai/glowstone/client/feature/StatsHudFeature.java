package ai.glowstone.client.feature;

import ai.glowstone.client.GlowstoneClient;
import ai.glowstone.client.hud.ArmorHudLayout;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;
import net.minecraft.core.BlockPos;

/** FPS and coordinates are separate movable HUD widgets. */
public final class StatsHudFeature extends ClientModule {
    private final Setting<Boolean> showFps = new Setting<Boolean>(
        "show_fps", "Show FPS", "Displays the current frames per second.", true, SettingCodecs.BOOLEAN
    );
    private final Setting<Boolean> showCoordinates = new Setting<Boolean>(
        "show_coordinates", "Show coordinates", "Displays the player's block coordinates.", true, SettingCodecs.BOOLEAN
    );

    public StatsHudFeature() {
        super("stats_hud", "Stats HUD", "Shows FPS and your current coordinates.", FeatureCategory.HUD, true);
        registerSetting(showFps);
        registerSetting(showCoordinates);
    }

    @Override
    protected void onInitialize() {
        HudRenderCallback.EVENT.register((graphics, tickCounter) -> {
            if (!isEnabled()) return;
            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui) return;

            int sw = minecraft.getWindow().getGuiScaledWidth();
            int sh = minecraft.getWindow().getGuiScaledHeight();
            ArmorHudLayout.syncViewport(sw, sh);

            int defaultY = GlowstoneClient.isModuleEnabled("brand_hud") ? 31 : 8;
            if (showFps.value()) {
                int x = ArmorHudLayout.x("fps", 8, sw, 72);
                int y = ArmorHudLayout.y("fps", defaultY, sh, 12);
                graphics.drawString(minecraft.font, "FPS " + minecraft.getFps(),
                    x, y, 0xFFE9EDF2, true);
            }

            if (showCoordinates.value()) {
                int coordinateDefaultY = defaultY + (showFps.value() ? 11 : 0);
                int x = ArmorHudLayout.x("coordinates", 8, sw, 132);
                int y = ArmorHudLayout.y("coordinates", coordinateDefaultY, sh, 12);
                BlockPos position = minecraft.player.blockPosition();
                String coordinates = String.format("XYZ %d  %d  %d",
                    position.getX(), position.getY(), position.getZ());
                graphics.drawString(minecraft.font, coordinates, x, y, 0xFFE9EDF2, true);
            }
        });
    }
}
