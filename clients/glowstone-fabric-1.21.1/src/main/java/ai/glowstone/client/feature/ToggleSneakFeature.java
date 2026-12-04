package ai.glowstone.client.feature;

import ai.glowstone.client.GlowstoneClient;
import ai.glowstone.client.mixin.KeyMappingAccessor;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import com.mojang.blaze3d.platform.InputConstants;
import net.minecraft.ChatFormatting;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.network.chat.Component;
import org.lwjgl.glfw.GLFW;

/** Independent toggle-sneak module. Physical Shift always takes priority. */
public final class ToggleSneakFeature extends ClientModule {
    private static boolean toggled;

    public ToggleSneakFeature() {
        super("toggle_sneak", "Toggle Sneak",
            "C toggles sneaking independently from Toggle Sprint. Press C again to turn it off.",
            FeatureCategory.MOVEMENT, true);
    }

    public static void toggle() {
        if (!GlowstoneClient.isModuleEnabled("toggle_sneak")) return;
        toggled = !toggled;
        Minecraft minecraft = Minecraft.getInstance();
        sync(minecraft);
        if (minecraft.player != null) {
            Component status = Component.literal("Toggle Sneak: ")
                .append(Component.literal(toggled ? "ON" : "OFF")
                    .withStyle(toggled ? ChatFormatting.GREEN : ChatFormatting.RED));
            minecraft.player.displayClientMessage(status, true);
        }
    }

    public static void sync(Minecraft minecraft) {
        if (minecraft == null || minecraft.options == null) return;
        boolean enabled = GlowstoneClient.isModuleEnabled("toggle_sneak");
        if (!enabled) toggled = false;
        boolean physicalDown = isPhysicalKeyDown(minecraft, minecraft.options.keyShift);
        minecraft.options.keyShift.setDown(physicalDown || (enabled && toggled));
    }

    private static boolean isPhysicalKeyDown(Minecraft minecraft, KeyMapping mapping) {
        InputConstants.Key bound = ((KeyMappingAccessor) (Object) mapping).glowstone$getBoundKey();
        int value = bound.getValue();
        long window = minecraft.getWindow().getWindow();
        if (bound.getType() == InputConstants.Type.KEYSYM) {
            return value >= 0 && value <= GLFW.GLFW_KEY_LAST
                && GLFW.glfwGetKey(window, value) == GLFW.GLFW_PRESS;
        }
        if (bound.getType() == InputConstants.Type.MOUSE) {
            return value >= 0 && value <= GLFW.GLFW_MOUSE_BUTTON_LAST
                && GLFW.glfwGetMouseButton(window, value) == GLFW.GLFW_PRESS;
        }
        return false;
    }

    @Override
    protected void onInitialize() {
        // Polls the actual bound key, so a lost release event cannot leave sneak stuck.
    }
}
