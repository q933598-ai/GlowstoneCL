package ai.glowstone.client.feature;

import ai.glowstone.client.hud.ArmorHudLayout;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import org.lwjgl.glfw.GLFW;

/** Draggable W/A/S/D, space and mouse-button visualizer. */
public final class KeystrokesHudFeature extends ClientModule {
    private static volatile boolean leftMouseDown;
    private static volatile boolean rightMouseDown;

    public KeystrokesHudFeature() {
        super("keystrokes", "Keystrokes",
            "Displays W/A/S/D, Space and left/right mouse clicks. Drag it in the HUD editor.",
            FeatureCategory.HUD, true);
    }

    public static void setMouseButton(int button, boolean down) {
        if (button == GLFW.GLFW_MOUSE_BUTTON_LEFT) leftMouseDown = down;
        if (button == GLFW.GLFW_MOUSE_BUTTON_RIGHT) rightMouseDown = down;
    }

    @Override
    protected void onInitialize() {
        HudRenderCallback.EVENT.register((graphics, tickCounter) -> {
            if (!isEnabled()) return;
            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui || minecraft.screen != null) return;

            int sw = minecraft.getWindow().getGuiScaledWidth();
            int sh = minecraft.getWindow().getGuiScaledHeight();
            ArmorHudLayout.syncViewport(sw, sh);
            int width = 68;
            int height = 76;
            int x = ArmorHudLayout.x("keystrokes", 8, sw, width);
            int y = ArmorHudLayout.y("keystrokes", sh - height - 8, sh, height);
            renderKeys(graphics, minecraft.font, x, y,
                minecraft.options.keyUp.isDown(),
                minecraft.options.keyLeft.isDown(),
                minecraft.options.keyDown.isDown(),
                minecraft.options.keyRight.isDown(),
                minecraft.options.keyJump.isDown(),
                leftMouseDown,
                rightMouseDown
            );
        });
    }

    public static void renderPreview(GuiGraphics graphics, Font font, int x, int y) {
        renderKeys(graphics, font, x, y, false, false, false, false, false, false, false);
    }

    private static void renderKeys(
        GuiGraphics graphics, Font font, int x, int y,
        boolean w, boolean a, boolean s, boolean d,
        boolean space, boolean leftMouse, boolean rightMouse
    ) {
        drawKey(graphics, font, x + 23, y, 22, 17, "W", w);
        drawKey(graphics, font, x, y + 19, 22, 17, "A", a);
        drawKey(graphics, font, x + 23, y + 19, 22, 17, "S", s);
        drawKey(graphics, font, x + 46, y + 19, 22, 17, "D", d);
        drawKey(graphics, font, x, y + 38, 68, 15, "SPACE", space);
        drawKey(graphics, font, x, y + 55, 33, 18, "LMB", leftMouse);
        drawKey(graphics, font, x + 35, y + 55, 33, 18, "RMB", rightMouse);
    }

    private static void drawKey(
        GuiGraphics graphics, Font font, int x, int y,
        int width, int height, String label, boolean pressed
    ) {
        int background = pressed ? 0xDDE9EDF2 : 0x800B1119;
        int foreground = pressed ? 0xFF19232E : 0xFFE5E9EF;
        int outline = pressed ? 0xFFE9EDF2 : 0x8097A3B1;
        graphics.fill(x, y, x + width, y + height, background);
        graphics.renderOutline(x, y, width, height, outline);
        graphics.drawCenteredString(font, label, x + width / 2, y + Math.max(2, (height - 8) / 2),
            foreground);
    }
}
