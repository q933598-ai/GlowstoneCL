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

/** Inventory-style armor slots with translucent vanilla-like backgrounds. */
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
            "Shows equipped armor in translucent inventory-style slots.",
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
            ArmorHudLayout.syncViewport(screenWidth, screenHeight);
            for (EquipmentSlot slot : DISPLAY_ORDER) {
                ItemStack stack = minecraft.player.getItemBySlot(slot);
                int x = ArmorHudLayout.x(slot, screenWidth);
                int y = ArmorHudLayout.y(slot, screenHeight);
                drawInventorySlot(graphics, x, y);
                if (stack.isEmpty()) continue;
                graphics.renderItem(stack, x + 2, y + 2);
                if (showDurability.value()) {
                    graphics.renderItemDecorations(minecraft.font, stack, x + 2, y + 2);
                }
            }
        });
    }

    /** Translucent 20x20 slot inspired by the vanilla inventory slot surface. */
    public static void drawInventorySlot(net.minecraft.client.gui.GuiGraphics graphics, int x, int y) {
        graphics.fill(x, y, x + ArmorHudLayout.CELL_SIZE, y + ArmorHudLayout.CELL_SIZE, 0xA05A5A5A);
        graphics.fill(x + 1, y + 1, x + ArmorHudLayout.CELL_SIZE - 1,
            y + ArmorHudLayout.CELL_SIZE - 1, 0x76505050);
        graphics.fill(x + 2, y + 2, x + ArmorHudLayout.CELL_SIZE - 2,
            y + ArmorHudLayout.CELL_SIZE - 2, 0x60404040);
        graphics.fill(x + 1, y + 1, x + ArmorHudLayout.CELL_SIZE - 1, y + 2, 0x80FFFFFF);
        graphics.fill(x + 1, y + 2, x + 2, y + ArmorHudLayout.CELL_SIZE - 1, 0x70FFFFFF);
        graphics.fill(x + 2, y + ArmorHudLayout.CELL_SIZE - 2,
            x + ArmorHudLayout.CELL_SIZE - 1, y + ArmorHudLayout.CELL_SIZE - 1, 0x80000000);
        graphics.fill(x + ArmorHudLayout.CELL_SIZE - 2, y + 2,
            x + ArmorHudLayout.CELL_SIZE - 1, y + ArmorHudLayout.CELL_SIZE - 2, 0x80000000);
    }
}
