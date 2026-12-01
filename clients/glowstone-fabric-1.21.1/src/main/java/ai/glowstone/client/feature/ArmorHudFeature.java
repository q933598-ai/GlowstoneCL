package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;

/**
 * Minimal Feather-style armor status: only equipped pieces are shown as item icons.
 */
public final class ArmorHudFeature extends ClientModule {
    private static final EquipmentSlot[] DISPLAY_ORDER = {
        EquipmentSlot.HEAD,
        EquipmentSlot.CHEST,
        EquipmentSlot.LEGS,
        EquipmentSlot.FEET
    };

    private final Setting<Boolean> showDurability = new Setting<Boolean>(
        "show_durability",
        "Show durability",
        "Shows Minecraft's small durability indicator below each equipped item.",
        true,
        SettingCodecs.BOOLEAN
    );

    public ArmorHudFeature() {
        super(
            "armor_hud",
            "Armor Status",
            "Shows only the armor pieces you are currently wearing.",
            FeatureCategory.HUD,
            true
        );
        registerSetting(showDurability);
    }

    @Override
    protected void onInitialize() {
        HudRenderCallback.EVENT.register((graphics, tickCounter) -> {
            if (!isEnabled()) {
                return;
            }

            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui) {
                return;
            }

            int equippedCount = 0;
            for (EquipmentSlot slot : DISPLAY_ORDER) {
                if (!minecraft.player.getItemBySlot(slot).isEmpty()) {
                    equippedCount++;
                }
            }
            if (equippedCount == 0) {
                return;
            }

            // Compact strip centered just above the hotbar. No empty slots,
            // labels, large tiles, or separate cards.
            int itemSpacing = 20;
            int totalWidth = equippedCount * itemSpacing;
            int startX = (minecraft.getWindow().getGuiScaledWidth() - totalWidth) / 2;
            int top = minecraft.getWindow().getGuiScaledHeight() - 49;

            graphics.fill(startX - 3, top - 3, startX + totalWidth + 1, top + 20, 0x70070A0F);

            int visibleIndex = 0;
            for (EquipmentSlot slot : DISPLAY_ORDER) {
                ItemStack stack = minecraft.player.getItemBySlot(slot);
                if (stack.isEmpty()) {
                    continue;
                }

                int x = startX + visibleIndex * itemSpacing;
                graphics.renderItem(stack, x + 2, top);
                if (showDurability.value()) {
                    graphics.renderItemDecorations(minecraft.font, stack, x + 2, top);
                }
                visibleIndex++;
            }
        });
    }
}
