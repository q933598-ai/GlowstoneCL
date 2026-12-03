package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;

/** Independent color presets for the glint on held items and worn armor. */
public final class EnchantmentGlowFeature extends ClientModule {
    public static final int[] COLORS = {
        0xFFFFFFFF, 0xFF5BE7E1, 0xFF6D9CFF, 0xFFB58AFF,
        0xFFFFC56E, 0xFFFF697D, 0xFF75D69A, 0xFFFF8FCB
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

    public EnchantmentGlowFeature() {
        super("enchantment_glow", "Enchantment Colors",
            "Customizes enchantment glint colors separately for items and armor.",
            FeatureCategory.VISUAL, true);
        registerSetting(itemColor);
        registerSetting(armorColor);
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

    public static String colorName(int selected) {
        return COLOR_NAMES[Math.max(0, Math.min(COLOR_NAMES.length - 1, selected))];
    }

    @Override
    protected void onInitialize() {
        // ShaderInstanceMixin applies the selected tint to vanilla glint shaders.
    }
}
