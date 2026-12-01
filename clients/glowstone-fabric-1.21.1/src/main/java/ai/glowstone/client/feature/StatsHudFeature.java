package ai.glowstone.client.feature;

import ai.glowstone.client.GlowstoneClient;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;
import net.minecraft.core.BlockPos;

/**
 * A small FPS and coordinate HUD which moves up when the brand panel is disabled.
 */
public final class StatsHudFeature extends ClientModule {
    private final Setting<Boolean> showFps = new Setting<Boolean>(
        "show_fps",
        "Show FPS",
        "Displays the current frames per second.",
        true,
        SettingCodecs.BOOLEAN
    );

    private final Setting<Boolean> showCoordinates = new Setting<Boolean>(
        "show_coordinates",
        "Show coordinates",
        "Displays the player's block coordinates.",
        true,
        SettingCodecs.BOOLEAN
    );

    public StatsHudFeature() {
        super(
            "stats_hud",
            "Stats HUD",
            "Shows FPS and your current coordinates.",
            FeatureCategory.HUD,
            true
        );
        registerSetting(showFps);
        registerSetting(showCoordinates);
    }

    @Override
    protected void onInitialize() {
        HudRenderCallback.EVENT.register((graphics, tickCounter) -> {
            if (!isEnabled()) {
                return;
            }

            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui) {
                return;
            }

            int y = GlowstoneClient.isModuleEnabled("brand_hud") ? 31 : 8;
            int line = 0;
            if (showFps.value()) {
                graphics.drawString(
                    minecraft.font,
                    "FPS " + minecraft.getFps(),
                    8,
                    y + line++ * 11,
                    0xFFE9EDF2,
                    true
                );
            }

            if (showCoordinates.value()) {
                BlockPos position = minecraft.player.blockPosition();
                String coordinates = String.format(
                    "XYZ %d  %d  %d",
                    position.getX(),
                    position.getY(),
                    position.getZ()
                );
                graphics.drawString(
                    minecraft.font,
                    coordinates,
                    8,
                    y + line * 11,
                    0xFFE9EDF2,
                    true
                );
            }
        });
    }
}
