package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ArmorItem;
import net.minecraft.world.item.ItemStack;

/** Tints the vanilla armor meter using the material currently worn by the player. */
public final class ArmorBarStyleFeature extends ClientModule {
    private static ArmorBarStyleFeature instance;

    private final Setting<Boolean> enchantedShimmer = new Setting<Boolean>(
        "enchanted_shimmer", "Enchanted shimmer",
        "Cycles through a luminous gradient while any equipped armor piece is enchanted.",
        true, SettingCodecs.BOOLEAN
    );

    public ArmorBarStyleFeature() {
        super("armor_bar_style", "Armor Bar Colors",
            "Colors the armor meter by the worn armor material. Disable the module to restore vanilla white.",
            FeatureCategory.HUD, true);
        registerSetting(enchantedShimmer);
        instance = this;
    }

    public static int tintFor(Player player) {
        ArmorBarStyleFeature feature = instance;
        if (feature == null || !feature.isEnabled() || player == null) return 0xFFFFFFFF;

        if (feature.enchantedShimmer.value() && hasEnchantedArmor(player)) {
            float hue = (System.currentTimeMillis() % 4200L) / 4200.0F;
            return java.awt.Color.HSBtoRGB(hue, 0.72F, 1.0F) | 0xFF000000;
        }

        return materialColor(player);
    }

    private static boolean hasEnchantedArmor(Player player) {
        for (ItemStack stack : player.getArmorSlots()) {
            if (!stack.isEmpty() && stack.isEnchanted()) return true;
        }
        return false;
    }

    private static int materialColor(Player player) {
        int red = 0;
        int green = 0;
        int blue = 0;
        int count = 0;

        for (ItemStack stack : player.getArmorSlots()) {
            if (stack.isEmpty() || !(stack.getItem() instanceof ArmorItem armor)) continue;
            String material = armor.getMaterial().unwrapKey()
                .map(key -> key.location().getPath()).orElse("");
            int color = colorForMaterial(material);
            red += (color >> 16) & 0xFF;
            green += (color >> 8) & 0xFF;
            blue += color & 0xFF;
            count++;
        }

        if (count == 0) return 0xFFFFFFFF;
        return 0xFF000000 | ((red / count) << 16) | ((green / count) << 8) | (blue / count);
    }

    private static int colorForMaterial(String material) {
        return switch (material) {
            case "netherite" -> 0xFF34313B;
            case "diamond" -> 0xFF63D6D1;
            case "gold", "golden" -> 0xFFFFC94F;
            case "iron" -> 0xFFCDD4DE;
            case "chain", "chainmail" -> 0xFF91A0B1;
            case "leather" -> 0xFFAA6B43;
            case "turtle_scute", "turtle" -> 0xFF77AF70;
            default -> 0xFFE7EAF0;
        };
    }

    @Override
    protected void onInitialize() {
        // ArmorBarMixin applies the selected tint around Gui.renderArmor.
    }
}
