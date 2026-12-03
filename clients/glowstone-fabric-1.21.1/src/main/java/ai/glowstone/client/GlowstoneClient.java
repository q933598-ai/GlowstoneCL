package ai.glowstone.client;

import ai.glowstone.client.feature.ArmorHudFeature;
import ai.glowstone.client.feature.AppleSkinHudFeature;
import ai.glowstone.client.feature.BrandHudFeature;
import ai.glowstone.client.feature.EffectTimersHudFeature;
import ai.glowstone.client.feature.PerspectiveHudFeature;
import ai.glowstone.client.feature.StatsHudFeature;
import ai.glowstone.client.feature.WaypointFeature;
import ai.glowstone.client.hud.GlowstoneIconRenderer;
import ai.glowstone.client.screen.GlowstoneHudEditorScreen;
import ai.glowstone.client.screen.GlowstoneMenuScreen;
import ai.glowstone.client.screen.GlowstoneWaypointScreen;
import ai.glowstone.client.waypoint.WaypointManager;
import ai.glowstone.client.waypoint.XaeroWaypointCompat;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureRegistry;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.core.BlockPos;
import com.mojang.blaze3d.platform.InputConstants;
import org.lwjgl.glfw.GLFW;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class GlowstoneClient implements ClientModInitializer {
    public static final String VERSION = "0.1.5";
    private static final Logger LOGGER = LoggerFactory.getLogger("Glowstone");
    private static final FeatureRegistry FEATURES = new FeatureRegistry();

    private static KeyMapping openMenuKey;
    private static KeyMapping hudEditorKey;
    private static KeyMapping waypointMenuKey;
    private static KeyMapping addWaypointKey;

    @Override
    public void onInitializeClient() {
        FEATURES.register(new BrandHudFeature());
        FEATURES.register(new StatsHudFeature());
        FEATURES.register(new ArmorHudFeature());
        FEATURES.register(new PerspectiveHudFeature());
        FEATURES.register(new EffectTimersHudFeature());
        FEATURES.register(new WaypointFeature());
        FEATURES.register(new AppleSkinHudFeature());

        openMenuKey = KeyBindingHelper.registerKeyBinding(new KeyMapping(
            "key.glowstone.open_menu", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_RIGHT_SHIFT, "category.glowstone"));
        hudEditorKey = KeyBindingHelper.registerKeyBinding(new KeyMapping(
            "key.glowstone.hud_editor", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_F6, "category.glowstone"));
        waypointMenuKey = KeyBindingHelper.registerKeyBinding(new KeyMapping(
            "key.glowstone.waypoints", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_F7, "category.glowstone"));
        addWaypointKey = KeyBindingHelper.registerKeyBinding(new KeyMapping(
            "key.glowstone.add_waypoint", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_F8, "category.glowstone"));

        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            XaeroWaypointCompat.tick(client);
            while (openMenuKey.consumeClick()) {
                client.setScreen(client.screen instanceof GlowstoneMenuScreen ? null : new GlowstoneMenuScreen());
            }
            while (hudEditorKey.consumeClick()) {
                if (client.screen instanceof GlowstoneHudEditorScreen) client.setScreen(null);
                else if (client.player != null) client.setScreen(new GlowstoneHudEditorScreen());
            }
            while (waypointMenuKey.consumeClick()) {
                if (client.screen instanceof GlowstoneWaypointScreen) client.setScreen(null);
                else if (client.player != null) client.setScreen(new GlowstoneWaypointScreen());
            }
            while (addWaypointKey.consumeClick()) {
                if (client.player == null || client.level == null) continue;
                BlockPos pos = client.player.blockPosition();
                var waypoint = WaypointManager.add(WaypointManager.nextDefaultName(),
                    client.level.dimension().location().toString(), pos.getX(), pos.getY(), pos.getZ());
                if (waypoint != null) {
                    client.player.displayClientMessage(
                        net.minecraft.network.chat.Component.literal("Waypoint saved: " + waypoint.name()), true);
                }
            }
        });

        HudRenderCallback.EVENT.register((graphics, tickCounter) -> {
            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || !minecraft.getDebugOverlay().showDebugScreen()) return;
            String label = "GLOWSTONE CLIENT " + VERSION;
            int iconSize = 10;
            int left = 8;
            int top = minecraft.getWindow().getGuiScaledHeight() - 17;
            int textWidth = minecraft.font.width(label);
            int boxWidth = iconSize + 5 + textWidth + 8;
            graphics.fill(left - 4, top - 3, left + boxWidth, top + 12, 0xC90B1119);
            GlowstoneIconRenderer.render(graphics, left, top, iconSize, 0xFFFFFFFF, 0xFF0B1119);
            graphics.drawString(minecraft.font, label, left + iconSize + 5, top + 1, 0xFFFFFFFF, true);
        });

        LOGGER.info("Glowstone Client {} initialized. Right Shift: ClickGUI, F6: HUD editor, F7: waypoints, F8: quick waypoint.",
            VERSION);
    }

    public static FeatureRegistry features() { return FEATURES; }

    public static boolean isModuleEnabled(String id) {
        for (ClientModule module : FEATURES.modules()) {
            if (module.id().equals(id)) return module.isEnabled();
        }
        return false;
    }
}
