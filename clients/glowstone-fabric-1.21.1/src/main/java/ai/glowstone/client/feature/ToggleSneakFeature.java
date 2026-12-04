package ai.glowstone.client.feature;

import ai.glowstone.client.GlowstoneClient;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import net.minecraft.ChatFormatting;
import net.minecraft.client.Minecraft;
import net.minecraft.network.chat.Component;
import com.mojang.blaze3d.platform.InputConstants;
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

    private static boolean isPhysicalKeyDown(Minecraft minecraft, net.minecraft.client.KeyMapping mapping) {
        if (mapping.getKey().getType() != InputConstants.Type.KEYSYM) return false;
        int keyCode = mapping.getKey().getValue();
        if (keyCode < 0 || keyCode > GLFW.GLFW_KEY_LAST) return false;
        return GLFW.glfwGetKey(minecraft.getWindow().getWindow(), keyCode) == GLFW.GLFW_PRESS;
    }

    @Override
    protected void onInitialize() {
        // Physical input is polled directly so a lost key-release event cannot leave sneak stuck.
    }
}
