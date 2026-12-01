package ai.glowstone.client;

import ai.glowstone.client.feature.ArmorHudFeature;
import ai.glowstone.client.feature.BrandHudFeature;
import ai.glowstone.client.feature.StatsHudFeature;
import ai.glowstone.client.screen.GlowstoneMenuScreen;
import ai.glowstone.core.feature.FeatureRegistry;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import com.mojang.blaze3d.platform.InputConstants;
import org.lwjgl.glfw.GLFW;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class GlowstoneClient implements ClientModInitializer {
    public static final String VERSION = "0.1.2";

    private static final Logger LOGGER = LoggerFactory.getLogger("Glowstone");
    private static final FeatureRegistry FEATURES = new FeatureRegistry();

    private static KeyMapping openMenuKey;

    @Override
    public void onInitializeClient() {
        FEATURES.register(new BrandHudFeature());
        FEATURES.register(new StatsHudFeature());
        FEATURES.register(new ArmorHudFeature());

        openMenuKey = KeyBindingHelper.registerKeyBinding(new KeyMapping(
            "key.glowstone.open_menu",
            InputConstants.Type.KEYSYM,
            GLFW.GLFW_KEY_RIGHT_SHIFT,
            "category.glowstone"
        ));

        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (openMenuKey.consumeClick()) {
                if (client.screen instanceof GlowstoneMenuScreen) {
                    client.setScreen(null);
                } else {
                    client.setScreen(new GlowstoneMenuScreen());
                }
            }
        });

        // Avoid patching DebugScreenOverlay's return values: draw a small label
        // in a free area of the HUD only while F3 is visible.
        HudRenderCallback.EVENT.register((graphics, tickCounter) -> {
            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null
                || minecraft.options.hideGui
                || !minecraft.getDebugOverlay().showDebugScreen()) {
                return;
            }

            String label = "GLOWSTONE CLIENT " + VERSION;
            int left = 8;
            int top = minecraft.getWindow().getGuiScaledHeight() - 14;
            int textWidth = minecraft.font.width(label);

            graphics.fill(left - 4, top - 3, left + textWidth + 6, top + 10, 0xC90B1119);
            graphics.fill(left - 4, top - 3, left - 2, top + 10, 0xFFFFC56E);
            graphics.drawString(minecraft.font, label, left + 1, top - 1, 0xFFFFD89A, true);
        });

        LOGGER.info(
            "Glowstone Client {} initialized with {} feature(s). Press Right Shift to open the menu.",
            VERSION,
            FEATURES.all().size()
        );
    }

    public static FeatureRegistry features() {
        return FEATURES;
    }
}
