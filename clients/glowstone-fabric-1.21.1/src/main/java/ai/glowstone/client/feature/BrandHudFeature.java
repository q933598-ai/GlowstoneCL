package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientFeature;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;

/**
 * Small first-run marker proving that the Glowstone client code is active
 * inside the game. This will later be replaced by the configurable HUD system.
 */
public final class BrandHudFeature extends ClientFeature {
    private static final int PANEL_COLOR = 0xB512151B;
    private static final int ACCENT_COLOR = 0xFFE6B862;
    private static final int TEXT_COLOR = 0xFFF0F1F4;

    public BrandHudFeature() {
        super("brand_hud", "Glowstone Brand HUD", true);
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

            graphics.fill(6, 6, 112, 25, PANEL_COLOR);
            graphics.fill(6, 6, 8, 25, ACCENT_COLOR);
            graphics.drawString(minecraft.font, "GLOWSTONE", 14, 12, TEXT_COLOR, true);
        });
    }
}
