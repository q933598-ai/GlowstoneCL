package ai.glowstone.client.feature;

import ai.glowstone.client.hud.ArmorHudLayout;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;

/** Small, draggable Glowstone brand badge. */
public final class BrandHudFeature extends ClientModule {
    private static final int PANEL_RGB = 0x0012151B;
    private static final int ACCENT_COLOR = 0xFFE6B862;
    private static final int TEXT_COLOR = 0xFFF0F1F4;

    private final Setting<Integer> panelOpacity = new Setting<Integer>(
        "panel_opacity", "Panel opacity",
        "Opacity of the brand HUD background.",
        70, SettingCodecs.INTEGER, value -> value >= 0 && value <= 100
    );

    public BrandHudFeature() {
        super("brand_hud", "Glowstone Brand HUD",
            "Displays a small movable Glowstone marker in the game HUD.",
            FeatureCategory.HUD, true);
        registerSetting(panelOpacity);
    }

    public Setting<Integer> panelOpacity() {
        return panelOpacity;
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
            int x = ArmorHudLayout.x("brand_hud", 6, sw, 106);
            int y = ArmorHudLayout.y("brand_hud", 6, sh, 19);

            int alpha = panelOpacity.value() * 255 / 100;
            int panelColor = (alpha << 24) | PANEL_RGB;
            graphics.fill(x, y, x + 106, y + 19, panelColor);
            graphics.fill(x, y, x + 2, y + 19, ACCENT_COLOR);
            graphics.drawString(minecraft.font, "GLOWSTONE", x + 8, y + 6, TEXT_COLOR, true);
        });
    }
}
