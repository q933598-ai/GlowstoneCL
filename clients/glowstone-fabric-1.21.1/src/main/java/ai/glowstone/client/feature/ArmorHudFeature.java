package ai.glowstone.client.feature;

import ai.glowstone.client.hud.ArmorHudLayout;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;

/**
 * Feather-style equipment HUD. Each worn piece is rendered in its own draggable cell.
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
        "Shows the usual Minecraft durability indicator in each armor cell.",
        true,
        SettingCodecs.BOOLEAN
    );

    public ArmorHudFeature() {
        super(
            "armor_hud",
            "Armor Status",
            "Shows each equipped armor piece in its own movable inventory-style cell.",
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

            int screenWidth = minecraft.getWindow().getGuiScaledWidth();
            int screenHeight = minecraft.getWindow().getGuiScaledHeight();

            for (EquipmentSlot slot : DISPLAY_ORDER) {
                ItemStack stack = minecraft.player.getItemBySlot(slot);
                if (stack.isEmpty()) {
                    continue;
                }

                int x = ArmorHudLayout.x(slot, screenWidth);
                int y = ArmorHudLayout.y(slot, screenHeight);
                graphics.fill(x, y, x + ArmorHudLayout.CELL_SIZE, y + ArmorHudLayout.CELL_SIZE, 0x990B1017);
                graphics.fill(x, y, x + ArmorHudLayout.CELL_SIZE, y + 1, 0xAA8290A2);
                graphics.fill(x, y + ArmorHudLayout.CELL_SIZE - 1, x + ArmorHudLayout.CELL_SIZE,
                    y + ArmorHudLayout.CELL_SIZE, 0xAA8290A2);
                graphics.fill(x, y, x + 1, y + ArmorHudLayout.CELL_SIZE, 0xAA8290A2);
                graphics.fill(x + ArmorHudLayout.CELL_SIZE - 1, y, x + ArmorHudLayout.CELL_SIZE,
                    y + ArmorHudLayout.CELL_SIZE, 0xAA8290A2);

                graphics.renderItem(stack, x + 3, y + 3);
                if (showDurability.value()) {
                    graphics.renderItemDecorations(minecraft.font, stack, x + 3, y + 3);
                }
            }
        });
    }
}
