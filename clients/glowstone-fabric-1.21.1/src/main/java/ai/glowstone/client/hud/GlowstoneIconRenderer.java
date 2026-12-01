package ai.glowstone.client.hud;

import net.minecraft.client.gui.GuiGraphics;

/**
 * Tiny monochrome pixel mark used by Glowstone's in-game overlays.
 */
public final class GlowstoneIconRenderer {
    private GlowstoneIconRenderer() {
    }

    public static void render(GuiGraphics graphics, int x, int y, int size, int color, int cutoutColor) {
        int unit = Math.max(1, size / 8);

        // A compact, block-like outline with a small glowing core.
        graphics.fill(x + 2 * unit, y, x + 6 * unit, y + 2 * unit, color);
        graphics.fill(x, y + 2 * unit, x + 8 * unit, y + 6 * unit, color);
        graphics.fill(x + 2 * unit, y + 6 * unit, x + 6 * unit, y + 8 * unit, color);

        graphics.fill(x + 2 * unit, y + 2 * unit, x + 6 * unit, y + 6 * unit, cutoutColor);
        graphics.fill(x + 3 * unit, y + 3 * unit, x + 5 * unit, y + 5 * unit, color);
    }
}
