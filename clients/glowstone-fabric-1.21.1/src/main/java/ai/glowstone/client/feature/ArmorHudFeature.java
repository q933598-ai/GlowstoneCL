package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;
import net.minecraft.network.chat.Component;

/**
 * Displays all four worn armor pieces and their remaining durability.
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
        "Displays remaining durability for each equipped armor piece.",
        true,
        SettingCodecs.BOOLEAN
    );

    private final Setting<Boolean> showEmptySlots = new Setting<Boolean>(
        "show_empty_slots",
        "Show empty slots",
        "Keeps all four armor positions visible even when a slot is empty.",
        true,
        SettingCodecs.BOOLEAN
    );

    public ArmorHudFeature() {
        super(
            "armor_hud",
            "Armor HUD",
            "Shows helmet, chestplate, leggings and boots with their remaining durability.",
            FeatureCategory.HUD,
            true
        );
        registerSetting(showDurability);
        registerSetting(showEmptySlots);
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

            final int tileWidth = 52;
            final int tileHeight = 38;
            final int gap = 4;
            int totalWidth = tileWidth * DISPLAY_ORDER.length + gap * (DISPLAY_ORDER.length - 1);
            int left = minecraft.getWindow().getGuiScaledWidth() - totalWidth - 8;
            int top = minecraft.getWindow().getGuiScaledHeight() - tileHeight - 8;

            for (int index = 0; index < DISPLAY_ORDER.length; index++) {
                EquipmentSlot slot = DISPLAY_ORDER[index];
                ItemStack stack = minecraft.player.getItemBySlot(slot);
                if (stack.isEmpty() && !showEmptySlots.value()) {
                    continue;
                }

                int x = left + index * (tileWidth + gap);
                graphics.fill(x, top, x + tileWidth, top + tileHeight, 0xB010151D);
                graphics.fill(x, top, x + tileWidth, top + 1, 0xFF465363);

                if (stack.isEmpty()) {
                    graphics.drawString(minecraft.font, Component.literal(slotLabel(slot)),
                        x + 7, top + 13, 0xFF748194, true);
                    if (showDurability.value()) {
                        graphics.fill(x + 5, top + 29, x + tileWidth - 5, top + 32, 0xFF303946);
                    }
                    continue;
                }

                graphics.renderItem(stack, x + 2, top + 3);

                if (showDurability.value()) {
                    int maxDamage = stack.getMaxDamage();
                    if (maxDamage > 0) {
                        int remaining = Math.max(0, maxDamage - stack.getDamageValue());
                        int percent = Math.round(remaining * 100.0F / maxDamage);
                        int color = durabilityColor(percent);
                        graphics.drawString(minecraft.font, Component.literal(percent + "%"),
                            x + 22, top + 8, color, true);

                        int barLeft = x + 5;
                        int barTop = top + 29;
                        int barWidth = tileWidth - 10;
                        graphics.fill(barLeft, barTop, barLeft + barWidth, barTop + 3, 0xFF303946);
                        int filledWidth = Math.round(barWidth * (percent / 100.0F));
                        if (filledWidth > 0) {
                            graphics.fill(barLeft, barTop, barLeft + filledWidth, barTop + 3, color);
                        }
                    } else {
                        graphics.drawString(minecraft.font, Component.literal("—"),
                            x + 23, top + 8, 0xFF9BA7B5, true);
                    }
                }
            }
        });
    }

    private static String slotLabel(EquipmentSlot slot) {
        switch (slot) {
            case HEAD:
                return "HEAD";
            case CHEST:
                return "CHEST";
            case LEGS:
                return "LEGS";
            case FEET:
                return "BOOTS";
            default:
                return "ITEM";
        }
    }

    private static int durabilityColor(int percent) {
        if (percent > 50) {
            return 0xFF65D58A;
        }
        if (percent > 20) {
            return 0xFFE6B862;
        }
        return 0xFFE56B72;
    }
}
