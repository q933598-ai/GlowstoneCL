package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;

/** Enables Minecraft's own nameplate renderer for the local player in third person. */
public final class PerspectiveHudFeature extends ClientModule {
    private static PerspectiveHudFeature instance;

    private final Setting<Boolean> showNickname = new Setting<Boolean>(
        "show_nickname", "Show nickname",
        "Shows your normal Minecraft nameplate above your own model in F5.",
        true, SettingCodecs.BOOLEAN
    );

    public PerspectiveHudFeature() {
        super("perspective_hud", "Player Name Tag",
            "Enables the vanilla nameplate above your own player model in third person.",
            FeatureCategory.VISUAL, true);
        registerSetting(showNickname);
        instance = this;
    }

    /** Queried by LivingEntityRendererMixin before vanilla decides whether to draw a nameplate. */
    public static boolean shouldShowOwnNameplate() {
        PerspectiveHudFeature feature = instance;
        return feature != null && feature.isEnabled() && feature.showNickname.value();
    }

    @Override
    protected void onInitialize() {
        // LivingEntityRendererMixin enables Minecraft's original nameplate path.
    }
}
