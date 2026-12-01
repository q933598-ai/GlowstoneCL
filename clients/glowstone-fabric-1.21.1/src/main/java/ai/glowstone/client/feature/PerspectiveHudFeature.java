package ai.glowstone.client.feature;

import ai.glowstone.client.hud.GlowstoneIconRenderer;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;

/**
 * Shows the player's name and Glowstone mark while the camera is in third person.
 */
public final class PerspectiveHudFeature extends ClientModule {
    private final Setting<Boolean> showNickname = new Setting<Boolean>(
        "show_nickname",
        "Show nickname",
        "Displays your in-game name while using the third-person camera (F5).",
        true,
        SettingCodecs.BOOLEAN
    );

    public PerspectiveHudFeature() {
        super(
            "perspective_hud",
            "Third-person Name",
            "Shows your nickname and the white Glowstone mark while using F5.",
            FeatureCategory.HUD,
            true
        );
        registerSetting(showNickname);
    }

    @Override
    protected void onInitialize() {
        HudRenderCallback.EVENT.register((graphics, tickCounter) -> {
            if (!isEnabled() || !showNickname.value()) {
                return;
            }

            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null
                || minecraft.options.hideGui
                || minecraft.options.getCameraType().isFirstPerson()) {
                return;
            }

            String nickname = minecraft.player.getName().getString();
            int iconSize = 10;
            int gap = 5;
            int padding = 7;
            int contentWidth = iconSize + gap + minecraft.font.width(nickname);
            int panelWidth = contentWidth + padding * 2;
            int left = (minecraft.getWindow().getGuiScaledWidth() - panelWidth) / 2;
            int top = 8;

            graphics.fill(left, top, left + panelWidth, top + 22, 0xA8090E15);
            graphics.fill(left, top, left + panelWidth, top + 1, 0x66FFFFFF);
            GlowstoneIconRenderer.render(graphics, left + padding, top + 6, iconSize,
                0xFFFFFFFF, 0xFF111923);
            graphics.drawString(minecraft.font, nickname,
                left + padding + iconSize + gap, top + 7, 0xFFFFFFFF, true);
        });
    }
}
