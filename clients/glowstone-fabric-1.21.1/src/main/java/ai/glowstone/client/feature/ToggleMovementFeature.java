package ai.glowstone.client.feature;

import ai.glowstone.client.GlowstoneClient;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import net.minecraft.client.Minecraft;
import net.minecraft.network.chat.Component;
import org.lwjgl.glfw.GLFW;

/** Toggle sneak and sprint without keeping the physical key held. */
public final class ToggleMovementFeature extends ClientModule {
    private static boolean sneakToggled;
    private static boolean sprintToggled;
    private static boolean physicalSneak;
    private static boolean physicalSprint;

    public ToggleMovementFeature() {
        super("toggle_movement", "Toggle Sneak / Sprint",
            "Use the configured toggle keys to keep sneaking or sprinting without holding the key.",
            FeatureCategory.MOVEMENT, true);
    }

    public static void toggleSneak() {
        if (!GlowstoneClient.isModuleEnabled("toggle_movement")) return;
        sneakToggled = !sneakToggled;
        Minecraft minecraft = Minecraft.getInstance();
        sync(minecraft);
        if (minecraft.player != null) {
            minecraft.player.displayClientMessage(
                Component.literal("Toggle Sneak: " + (sneakToggled ? "ON" : "OFF")), true);
        }
    }

    public static void toggleSprint() {
        if (!GlowstoneClient.isModuleEnabled("toggle_movement")) return;
        sprintToggled = !sprintToggled;
        Minecraft minecraft = Minecraft.getInstance();
        sync(minecraft);
        if (minecraft.player != null) {
            minecraft.player.displayClientMessage(
                Component.literal("Toggle Sprint: " + (sprintToggled ? "ON" : "OFF")), true);
        }
    }

    public static void onKeyboardInput(
        Minecraft minecraft, long window, int key, int scanCode, int action
    ) {
        if (minecraft.getWindow().getWindow() != window) return;
        boolean down = action != GLFW.GLFW_RELEASE;
        if (minecraft.options.keyShift.matches(key, scanCode)) physicalSneak = down;
        if (minecraft.options.keySprint.matches(key, scanCode)) physicalSprint = down;
        sync(minecraft);
    }

    public static void sync(Minecraft minecraft) {
        if (minecraft == null || minecraft.options == null) return;
        boolean enabled = GlowstoneClient.isModuleEnabled("toggle_movement");
        if (!enabled) {
            sneakToggled = false;
            sprintToggled = false;
        }
        minecraft.options.keyShift.setDown(physicalSneak || (enabled && sneakToggled));
        minecraft.options.keySprint.setDown(physicalSprint || (enabled && sprintToggled));
    }

    @Override
    protected void onInitialize() {
        // Keyboard state is synchronized by KeyboardHandlerMixin and the client tick.
    }
}
