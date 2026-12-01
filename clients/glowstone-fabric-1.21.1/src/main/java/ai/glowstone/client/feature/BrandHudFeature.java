package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;

/**
 * Small first-run module proving that the shared core and adapter bridge work.
 */
public final class BrandHudFeature extends ClientModule {
    private static final int PANEL_RGB = 0x0012151B;
    private static final int ACCENT_COLOR = 0xFFE6B862;
    private static final int TEXT_COLOR = 0xFFF0F1F4;

    private final Setting<Integer> panelOpacity = new Setting<Integer>(
        "panel_opacity",
        "Panel opacity",
        "Opacity of the brand HUD background.",
        70,
        SettingCodecs.INTEGER,
        value -> value >= 0 && value <= 100
    );

    public BrandHudFeature() {
        super(
            "brand_hud",
            "Glowstone Brand HUD",
            "Displays a small Glowstone marker in the game HUD.",
            FeatureCategory.HUD,
            true
        );
        registerSetting(panelOpacity);
    }

    public Setting<Integer> panelOpacity() {
        return panelOpacity;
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

            int alpha = panelOpacity.value() * 255 / 100;
            int panelColor = (alpha << 24) | PANEL_RGB;
            graphics.fill(6, 6, 112, 25, panelColor);
            graphics.fill(6, 6, 8, 25, ACCENT_COLOR);
            graphics.drawString(minecraft.font, "GLOWSTONE", 14, 12, TEXT_COLOR, true);
        });
    }
}
