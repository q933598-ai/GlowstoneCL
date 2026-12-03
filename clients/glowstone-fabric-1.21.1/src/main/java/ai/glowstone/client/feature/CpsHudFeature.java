package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;
import org.lwjgl.glfw.GLFW;

import java.util.ArrayDeque;
import java.util.Deque;

/** Counts left and right mouse presses over the last rolling second. */
public final class CpsHudFeature extends ClientModule {
    private static final long WINDOW_NANOS = 1_000_000_000L;
    private static final Deque<Long> LEFT_CLICKS = new ArrayDeque<Long>();
    private static final Deque<Long> RIGHT_CLICKS = new ArrayDeque<Long>();

    public CpsHudFeature() {
        super("cps_counter", "CPS Counter",
            "Displays left-click and right-clicks per second.",
            FeatureCategory.HUD, true);
    }

    public static synchronized void registerClick(int button) {
        long now = System.nanoTime();
        if (button == GLFW.GLFW_MOUSE_BUTTON_LEFT) {
            LEFT_CLICKS.addLast(now);
            trim(LEFT_CLICKS, now);
        } else if (button == GLFW.GLFW_MOUSE_BUTTON_RIGHT) {
            RIGHT_CLICKS.addLast(now);
            trim(RIGHT_CLICKS, now);
        }
    }

    private static void trim(Deque<Long> clicks, long now) {
        while (!clicks.isEmpty() && now - clicks.peekFirst() >= WINDOW_NANOS) {
            clicks.removeFirst();
        }
    }

    private static synchronized int count(Deque<Long> clicks, long now) {
        trim(clicks, now);
        return clicks.size();
    }

    @Override
    protected void onInitialize() {
        HudRenderCallback.EVENT.register((graphics, tickCounter) -> {
            if (!isEnabled()) return;
            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui || minecraft.screen != null) return;

            long now = System.nanoTime();
            int left = count(LEFT_CLICKS, now);
            int right = count(RIGHT_CLICKS, now);
            String label = "LMB " + left + "  |  RMB " + right + " CPS";
            int x = 8;
            int y = ai.glowstone.client.GlowstoneClient.isModuleEnabled("brand_hud") ? 54 : 31;
            int textWidth = minecraft.font.width(label);
            graphics.fill(x - 3, y - 3, x + textWidth + 4, y + 12, 0x990B1119);
            graphics.drawString(minecraft.font, label, x, y, 0xFFE9EDF2, true);
        });
    }
}
