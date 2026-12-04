package ai.glowstone.client.feature;

import ai.glowstone.client.hud.ArmorHudLayout;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;

/** Minimal armor HUD: floating item icons with optional durability values. */
public final class ArmorHudFeature extends ClientModule {
    private static final EquipmentSlot[] DISPLAY_ORDER = {
        EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET
    };

    private static ArmorHudFeature instance;

    private final Setting<Boolean> showDurability = new Setting<Boolean>(
        "show_durability", "Show durability bar",
        "Shows the usual Minecraft durability bar on each armor icon.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Boolean> showRemainingDurability = new Setting<Boolean>(
        "show_remaining_durability", "Show durability number",
        "Shows how many durability points remain, for example 458.",
        true, SettingCodecs.BOOLEAN
    );

    public ArmorHudFeature() {
        super("armor_hud", "Armor Status",
            "Shows floating armor icons without slot backgrounds, including remaining durability.",
            FeatureCategory.HUD, true);
        registerSetting(showDurability);
        registerSetting(showRemainingDurability);
        instance = this;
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
                if (stack.isEmpty()) continue;

                graphics.renderItem(stack, x + 2, y + 2);
                if (showDurability.value()) {
                    graphics.renderItemDecorations(minecraft.font, stack, x + 2, y + 2);
                }
                if (showRemainingDurability.value()) {
                    drawRemainingDurability(graphics, minecraft.font, stack, x, y);
                }
            }
        });
    }

    /** Kept for the HUD editor; intentionally draws nothing so armor icons have no slot panels. */
    @Deprecated
    public static void drawInventorySlot(GuiGraphics graphics, int x, int y) {
        // Transparent, background-free armor HUD.
    }

    public static void drawRemainingDurability(
        GuiGraphics graphics, Font font, ItemStack stack, int x, int y
    ) {
        ArmorHudFeature feature = instance;
        if (feature == null || !feature.isEnabled()
            || !feature.showRemainingDurability.value() || stack == null
            || stack.isEmpty() || stack.getMaxDamage() <= 0) {
            return;
        }

        int maximum = stack.getMaxDamage();
        int remaining = Math.max(0, maximum - stack.getDamageValue());
        String value = Integer.toString(remaining);
        int color = remaining <= maximum * 0.10F ? 0xFFFF6666
            : remaining <= maximum * 0.30F ? 0xFFFFCF70 : 0xFFFFFFFF;

        float scale = 0.58F;
        graphics.pose().pushPose();
        graphics.pose().translate(
            x + ArmorHudLayout.CELL_SIZE - 1 - font.width(value) * scale,
            y + 13.0F, 0.0F
        );
        graphics.pose().scale(scale, scale, 1.0F);
        graphics.drawString(font, value, 0, 0, color, true);
        graphics.pose().popPose();
    }
}
