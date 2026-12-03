package ai.glowstone.client.feature;

import ai.glowstone.client.hud.ArmorHudLayout;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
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

    private final Setting<Integer> displayMode = new Setting<Integer>(
        "display_mode", "CPS display",
        "Choose total CPS, left click, right click, or both counters.",
        0, SettingCodecs.INTEGER, value -> value >= 0 && value <= 3
    );

    public CpsHudFeature() {
        super("cps_counter", "CPS Counter",
            "Displays clicks per second in your selected layout.",
            FeatureCategory.HUD, true);
        registerSetting(displayMode);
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

    public static String displayModeName(int mode) {
        switch (Math.max(0, Math.min(3, mode))) {
            case 1: return "Left button";
            case 2: return "Right button";
            case 3: return "Left + Right";
            default: return "Total CPS";
        }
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
            String label;
            switch (displayMode.value()) {
                case 1: label = "LMB " + left + " CPS"; break;
                case 2: label = "RMB " + right + " CPS"; break;
                case 3: label = "LMB " + left + "  |  RMB " + right + " CPS"; break;
                default: label = "CPS " + (left + right); break;
            }

            int screenWidth = minecraft.getWindow().getGuiScaledWidth();
            int screenHeight = minecraft.getWindow().getGuiScaledHeight();
            ArmorHudLayout.syncViewport(screenWidth, screenHeight);
            int x = ArmorHudLayout.x("cps_counter", 8, screenWidth, 156);
            int y = ArmorHudLayout.y("cps_counter", 60, screenHeight, 16);
            int textWidth = minecraft.font.width(label);
            graphics.fill(x - 3, y - 3, x + textWidth + 4, y + 12, 0x990B1119);
            graphics.drawString(minecraft.font, label, x, y, 0xFFE9EDF2, true);
        });
    }
}
