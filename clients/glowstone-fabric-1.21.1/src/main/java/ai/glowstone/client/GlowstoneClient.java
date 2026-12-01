package ai.glowstone.client;

import ai.glowstone.client.feature.ArmorHudFeature;
import ai.glowstone.client.feature.BrandHudFeature;
import ai.glowstone.client.feature.StatsHudFeature;
import ai.glowstone.client.screen.GlowstoneMenuScreen;
import ai.glowstone.core.feature.FeatureRegistry;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.minecraft.client.KeyMapping;
import com.mojang.blaze3d.platform.InputConstants;
import org.lwjgl.glfw.GLFW;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class GlowstoneClient implements ClientModInitializer {
    public static final String VERSION = "0.1.1";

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
