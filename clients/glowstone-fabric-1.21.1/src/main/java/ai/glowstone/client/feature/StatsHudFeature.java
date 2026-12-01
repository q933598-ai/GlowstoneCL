package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;
import net.minecraft.network.chat.Component;
import net.minecraft.core.BlockPos;

/**
 * A small FPS and coordinate HUD backed by settings from Glowstone Core.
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

            int line = 0;
            if (showFps.value()) {
                graphics.drawString(
                    minecraft.font,
                    Component.literal("FPS " + minecraft.getFps()),
                    8,
                    31 + line++ * 11,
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
                    Component.literal(coordinates),
                    8,
                    31 + line * 11,
                    0xFFE9EDF2,
                    true
                );
            }
        });
    }
}
