package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.entity.player.Player;

/** Customizes AppleSkin's native saturation overlay color without drawing a second food HUD. */
public final class AppleSkinHudFeature extends ClientModule {
    private static final int[] COLORS = {
        0xFFFF5252, 0xFFFFA52E, 0xFFFFD34D, 0xFF72DDA5,
        0xFF62D9E8, 0xFF6FA8FF, 0xFFB58AFF, 0xFFFF83C3
    };
    private static final String[] COLOR_NAMES = {
        "Red", "Orange", "Gold", "Mint", "Cyan", "Blue", "Purple", "Pink"
    };

    private static AppleSkinHudFeature instance;

    private final Setting<Boolean> showSaturation = new Setting<Boolean>(
        "show_saturation", "Show saturation",
        "Shows or hides AppleSkin's native saturation overlay.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Integer> highlightColor = new Setting<Integer>(
        "highlight_color", "Saturation color",
        "Changes the tint of AppleSkin's saturation icons.",
        2, SettingCodecs.INTEGER, value -> value >= 0 && value < COLORS.length
    );

    public AppleSkinHudFeature() {
        super("appleskin_hud", "AppleSkin HUD",
            "Uses AppleSkin's native food HUD and adds a customizable saturation color.",
            FeatureCategory.HUD, true);
        registerSetting(showSaturation);
        registerSetting(highlightColor);
        instance = this;
    }

    public static String colorName(int preset) {
        return COLOR_NAMES[Math.max(0, Math.min(COLOR_NAMES.length - 1, preset))];
    }

    public static int colorCount() {
        return COLORS.length;
    }

    /** Compatibility accessors for the retired external-AppleSkin mixin class. */
    public static int saturationTint() {
        return COLORS[Math.max(0, Math.min(COLORS.length - 1,
            instance == null ? 2 : instance.highlightColor.value()))];
    }

    public static float saturationAlpha(float vanillaAlpha) {
        return instance == null || !instance.isEnabled() || !instance.showSaturation.value()
            ? 0.0F : vanillaAlpha;
    }

    /** ARGB tint consumed by the optional AppleSkin mixin. */
    public static int saturationTint() {
        AppleSkinHudFeature feature = instance;
        if (feature == null || !feature.isEnabled() || !feature.showSaturation.value()) {
            return 0xFFFFFFFF;
        }
        int index = Math.max(0, Math.min(COLORS.length - 1, feature.highlightColor.value()));
        return COLORS[index];
    }

    /** Alpha is set to zero when the user disables this overlay in Glowstone's ClickGUI. */
    public static float saturationAlpha(float vanillaAlpha) {
        AppleSkinHudFeature feature = instance;
        return feature == null || !feature.isEnabled() || !feature.showSaturation.value()
            ? 0.0F : vanillaAlpha;
    }

    /**
     * Fallback for users who add Glowstone manually without the launcher's default mod bundle.
     * With AppleSkin installed, its own renderer is used and this hook intentionally does nothing.
     */
    public static void renderFoodOverlay(GuiGraphics graphics, Player player, int top, int right) {
        if (FabricLoader.getInstance().isModLoaded("appleskin")) return;
        AppleSkinHudFeature feature = instance;
        if (feature == null || !feature.isEnabled() || !feature.showSaturation.value() || player == null) return;

        int saturationIcons = Math.min(10, (int) Math.ceil(
            Math.max(0.0F, Math.min(20.0F, player.getFoodData().getSaturationLevel())) / 2.0F));
        int color = saturationTint();
        for (int index = 0; index < saturationIcons; index++) {
            int x = right - 9 - index * 8;
            graphics.renderOutline(x, top, 9, 9, color);
        }
    }

    @Override
    protected void onInitialize() {
        // AppleSkin owns the food overlay; the mixin only changes its saturation tint.
    }
}
