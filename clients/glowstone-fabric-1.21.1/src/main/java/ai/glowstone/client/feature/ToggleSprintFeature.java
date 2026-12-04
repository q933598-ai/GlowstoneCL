package ai.glowstone.client.feature;

import ai.glowstone.client.GlowstoneClient;
import ai.glowstone.client.mixin.KeyMappingAccessor;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import com.mojang.blaze3d.platform.InputConstants;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.ChatFormatting;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.network.chat.Component;
import org.lwjgl.glfw.GLFW;

/** Independent toggle-sprint module with an always-visible enabled indicator. */
public final class ToggleSprintFeature extends ClientModule {
    private static boolean toggled;

    public ToggleSprintFeature() {
        super("toggle_sprint", "Toggle Sprint",
            "V toggles sprint independently from Toggle Sneak. Press V again to turn it off.",
            FeatureCategory.MOVEMENT, true);
    }

    public static void toggle() {
        if (!GlowstoneClient.isModuleEnabled("toggle_sprint")) return;
        toggled = !toggled;
        Minecraft minecraft = Minecraft.getInstance();
        sync(minecraft);
        if (!toggled && !isPhysicalSprintDown(minecraft) && minecraft.player != null) {
            minecraft.player.setSprinting(false);
        }
        if (minecraft.player != null) {
            Component status = Component.literal("Toggle Sprint: ")
                .append(Component.literal(toggled ? "ON" : "OFF")
                    .withStyle(toggled ? ChatFormatting.GREEN : ChatFormatting.RED));
            minecraft.player.displayClientMessage(status, true);
        }
    }

    public static void sync(Minecraft minecraft) {
        if (minecraft == null || minecraft.options == null) return;
        boolean enabled = GlowstoneClient.isModuleEnabled("toggle_sprint");
        boolean physicalDown = isPhysicalSprintDown(minecraft);
        if (!enabled && toggled) {
            toggled = false;
            if (!physicalDown && minecraft.player != null) {
                minecraft.player.setSprinting(false);
            }
        }
        minecraft.options.keySprint.setDown(physicalDown || (enabled && toggled));
    }

    private static boolean isPhysicalSprintDown(Minecraft minecraft) {
        if (minecraft == null || minecraft.options == null) return false;
        KeyMapping mapping = minecraft.options.keySprint;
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
        HudRenderCallback.EVENT.register((graphics, tickCounter) -> {
            if (!isEnabled() || !toggled) return;
            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui || minecraft.screen != null) return;

            String prefix = "Toggle Sprint: ";
            String state = "ON";
            int textWidth = minecraft.font.width(prefix) + minecraft.font.width(state);
            int x = 8;
            int y = minecraft.getWindow().getGuiScaledHeight() - 31;

            graphics.fill(x - 4, y - 3, x + textWidth + 18, y + 12, 0x70000000);
            graphics.fill(x, y + 3, x + 3, y + 6, 0xFF62E69A);
            graphics.drawString(minecraft.font, prefix, x + 8, y, 0xFFF3F5F8, false);
            graphics.drawString(minecraft.font, state,
                x + 8 + minecraft.font.width(prefix), y, 0xFF62E69A, true);
        });
    }
}
