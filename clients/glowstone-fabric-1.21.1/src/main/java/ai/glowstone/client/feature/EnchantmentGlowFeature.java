package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;

/** Independent, high-intensity color presets for held items and worn armor glints. */
public final class EnchantmentGlowFeature extends ClientModule {
    public static final int[] COLORS = {
        0xFFFFFFFF, 0xFF00F2FF, 0xFF3B8CFF, 0xFFB45CFF,
        0xFFFFB000, 0xFFFF3158, 0xFF00FF80, 0xFFFF35B8
    };
    public static final String[] COLOR_NAMES = {
        "Vanilla", "Aqua", "Blue", "Purple", "Gold", "Rose", "Mint", "Pink"
    };

    private static EnchantmentGlowFeature instance;

    private final Setting<Integer> itemColor = new Setting<Integer>(
        "item_glint_color", "Item glint color",
        "Changes the enchantment shine on swords, tools and held items.",
        0, SettingCodecs.INTEGER, value -> value >= 0 && value < COLORS.length
    );
    private final Setting<Integer> armorColor = new Setting<Integer>(
        "armor_glint_color", "Armor glint color",
        "Changes the enchantment shine on equipped armor.",
        0, SettingCodecs.INTEGER, value -> value >= 0 && value < COLORS.length
    );
    private final Setting<Integer> intensity = new Setting<Integer>(
        "glint_intensity", "Glint brightness",
        "Boosts the brightness of the enchantment shader.",
        2, SettingCodecs.INTEGER, value -> value >= 0 && value <= 4
    );

    public EnchantmentGlowFeature() {
        super("enchantment_glow", "Enchantment Colors",
            "Customizes bright enchantment glints separately for items and armor.",
            FeatureCategory.VISUAL, true);
        registerSetting(itemColor);
        registerSetting(armorColor);
        registerSetting(intensity);
        instance = this;
    }

    public static int colorForShader(String shaderName) {
        EnchantmentGlowFeature feature = instance;
        if (feature == null || !feature.isEnabled()) return 0xFFFFFFFF;

        boolean armor = shaderName != null
            && shaderName.toLowerCase(java.util.Locale.ROOT).contains("armor_entity_glint");
        int selected = armor ? feature.armorColor.value() : feature.itemColor.value();
        return COLORS[Math.max(0, Math.min(COLORS.length - 1, selected))];
    }

    public static float brightnessMultiplier() {
        EnchantmentGlowFeature feature = instance;
        return feature == null || !feature.isEnabled()
            ? 1.0F
            : 1.35F + Math.max(0, Math.min(4, feature.intensity.value())) * 0.25F;
    }

    public static String colorName(int selected) {
        return COLOR_NAMES[Math.max(0, Math.min(COLOR_NAMES.length - 1, selected))];
    }

    public static String intensityName(int selected) {
        float value = 1.35F + Math.max(0, Math.min(4, selected)) * 0.25F;
        return String.format(java.util.Locale.ROOT, "x%.2f", value);
    }

    @Override
    protected void onInitialize() {
        // ShaderInstanceMixin applies the selected tint and brightness to vanilla glint shaders.
    }
}
