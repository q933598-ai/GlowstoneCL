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

/** Inventory-style armor slots. Each worn piece is placed in its own movable cell. */
public final class ArmorHudFeature extends ClientModule {
    private static final EquipmentSlot[] DISPLAY_ORDER = {
        EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET
    };

    private final Setting<Boolean> showDurability = new Setting<Boolean>(
        "show_durability", "Show durability",
        "Shows the usual Minecraft durability indicator in each armor slot.",
        true, SettingCodecs.BOOLEAN
    );

    public ArmorHudFeature() {
        super("armor_hud", "Armor Status",
            "Shows equipped armor in classic 20x20 Minecraft inventory slots.",
            FeatureCategory.HUD, true);
        registerSetting(showDurability);
    }

    @Override
    protected void onInitialize() {
        HudRenderCallback.EVENT.register((graphics, tickCounter) -> {
            if (!isEnabled()) return;
            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui) return;

            int screenWidth = minecraft.getWindow().getGuiScaledWidth();
            int screenHeight = minecraft.getWindow().getGuiScaledHeight();
            for (EquipmentSlot slot : DISPLAY_ORDER) {
                ItemStack stack = minecraft.player.getItemBySlot(slot);
                if (stack.isEmpty()) continue;
                int x = ArmorHudLayout.x(slot, screenWidth);
                int y = ArmorHudLayout.y(slot, screenHeight);
                drawInventorySlot(graphics, x, y);
                graphics.renderItem(stack, x + 2, y + 2);
                if (showDurability.value()) {
                    graphics.renderItemDecorations(minecraft.font, stack, x + 2, y + 2);
                }
            }
        });
    }

    public static void drawInventorySlot(net.minecraft.client.gui.GuiGraphics graphics, int x, int y) {
        graphics.fill(x, y, x + ArmorHudLayout.CELL_SIZE, y + ArmorHudLayout.CELL_SIZE, 0xA98B8B8B);
        graphics.fill(x + 1, y + 1, x + ArmorHudLayout.CELL_SIZE - 1,
            y + ArmorHudLayout.CELL_SIZE - 1, 0x70373737);
        graphics.fill(x + 2, y + 2, x + ArmorHudLayout.CELL_SIZE - 2,
            y + ArmorHudLayout.CELL_SIZE - 2, 0x66555555);
        graphics.fill(x + 1, y + 1, x + ArmorHudLayout.CELL_SIZE - 1, y + 2, 0xBFC6C6C6);
        graphics.fill(x + 1, y + 2, x + 2, y + ArmorHudLayout.CELL_SIZE - 1, 0xBFC6C6C6);
        graphics.fill(x + 2, y + ArmorHudLayout.CELL_SIZE - 2,
            x + ArmorHudLayout.CELL_SIZE - 1, y + ArmorHudLayout.CELL_SIZE - 1, 0x85141414);
        graphics.fill(x + ArmorHudLayout.CELL_SIZE - 2, y + 2,
            x + ArmorHudLayout.CELL_SIZE - 1, y + ArmorHudLayout.CELL_SIZE - 2, 0x85141414);
    }
}
