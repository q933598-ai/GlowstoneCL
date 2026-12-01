package ai.glowstone.client.feature;

import ai.glowstone.client.hud.WorldLabelRenderer;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.WorldRenderEvents;
import net.minecraft.client.Minecraft;
import net.minecraft.world.phys.Vec3;

/** Renders the local player's nickname directly above their avatar in third person. */
public final class PerspectiveHudFeature extends ClientModule {
    private final Setting<Boolean> showNickname = new Setting<Boolean>(
        "show_nickname", "Show nickname",
        "Displays your own name above your player model when using the third-person camera (F5).",
        true, SettingCodecs.BOOLEAN
    );

    public PerspectiveHudFeature() {
        super("perspective_hud", "Player Name Tag",
            "Shows your nickname above your avatar in third person.",
            FeatureCategory.VISUAL, true);
        registerSetting(showNickname);
    }

    @Override
    protected void onInitialize() {
        WorldRenderEvents.AFTER_ENTITIES.register(context -> {
            if (!isEnabled() || !showNickname.value()) return;
            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui
                || minecraft.options.getCameraType().isFirstPerson()) return;

            var player = minecraft.player;
            Vec3 namePosition = new Vec3(player.getX(),
                player.getY() + player.getBbHeight() + 0.35, player.getZ());
            WorldLabelRenderer.draw(context, namePosition,
                "◆ " + player.getName().getString(), 0xFFFFFFFF);
        });
    }
}
