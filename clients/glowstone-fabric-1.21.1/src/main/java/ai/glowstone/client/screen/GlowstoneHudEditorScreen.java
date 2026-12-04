package ai.glowstone.client.screen;

import ai.glowstone.client.GlowstoneClient;
import ai.glowstone.client.feature.ArmorHudFeature;
import ai.glowstone.client.feature.EffectTimersHudFeature;
import ai.glowstone.client.feature.KeystrokesHudFeature;
import ai.glowstone.client.hud.ArmorHudLayout;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;

/** Drag-and-drop editor for every movable Glowstone HUD widget. */
public final class GlowstoneHudEditorScreen extends Screen {
    private static final EquipmentSlot[] SLOTS = {
        EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET
    };
    private static final String[] LABELS = {"HEAD", "CHEST", "LEGS", "FEET"};

    private String draggingWidget;
    private EquipmentSlot draggingSlot;
    private double dragOffsetX;
    private double dragOffsetY;

    public GlowstoneHudEditorScreen() {
        super(Component.literal("Glowstone HUD Editor"));
    }

    @Override
    public void renderBackground(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        graphics.fill(0, 0, width, height, 0xB9000000);
    }

    @Override
    public void render(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        super.render(graphics, mouseX, mouseY, partialTick);
        ArmorHudLayout.syncViewport(width, height);

        graphics.drawCenteredString(font, "GLOWSTONE HUD EDITOR", width / 2, 10, 0xFFFFFFFF);
        graphics.drawCenteredString(font, "DRAG ANY ELEMENT  ·  RELEASE TO SAVE",
            width / 2, 24, 0xFFB7C2D0);

        int resetLeft = width - 139;
        int resetTop = 9;
        graphics.fill(resetLeft, resetTop, resetLeft + 128, resetTop + 20, 0xFF6C4930);
        graphics.renderOutline(resetLeft, resetTop, 128, 20, 0xFFFFC56E);
        graphics.drawCenteredString(font, "DEFAULT OPTIONS", resetLeft + 64, resetTop + 6, 0xFFFFFFFF);

        renderWidget(graphics, "brand_hud", "GLOWSTONE", 6, 6, 106, 19, 0xA812151B);
        graphics.fill(widgetX("brand_hud", 6, 106), widgetY("brand_hud", 6, 19),
            widgetX("brand_hud", 6, 106) + 2, widgetY("brand_hud", 6, 19) + 19, 0xFFE6B862);

        int statsDefaultY = GlowstoneClient.isModuleEnabled("brand_hud") ? 31 : 8;
        renderWidget(graphics, "fps", "FPS 144", 8, statsDefaultY, 72, 12, 0x8F0B1119);
        renderWidget(graphics, "coordinates", "XYZ 128  64  -32",
            8, statsDefaultY + 11, 132, 12, 0x8F0B1119);
        renderWidget(graphics, "cps_counter", "LMB 6  |  RMB 6 CPS", 8, 60, 156, 16, 0x990B1119);

        if (EffectTimersHudFeature.isHorizontal()) {
            int effectWidth = 164;
            int effectHeight = 60;
            int effectX = widgetX("effect_timers_lunar", 8, effectWidth);
            int effectY = widgetY("effect_timers_lunar", Math.max(0, height / 2 - effectHeight / 2), effectHeight);
            Minecraft previewMinecraft = Minecraft.getInstance();
            java.util.List<net.minecraft.core.Holder<net.minecraft.world.effect.MobEffect>> effects =
                java.util.List.of(
                    net.minecraft.world.effect.MobEffects.MOVEMENT_SPEED,
                    net.minecraft.world.effect.MobEffects.REGENERATION,
                    net.minecraft.world.effect.MobEffects.DAMAGE_BOOST
                );
            String[] samples = {"Speed II  0:42", "Regeneration  1:08", "Strength  2:15"};
            for (int i = 0; i < samples.length; i++) {
                int rowY = effectY + i * 20;
                graphics.fill(effectX, rowY, effectX + effectWidth, rowY + 19, 0x65000000);
                graphics.blit(effectX + 1, rowY + 1, 0, 18, 18,
                    previewMinecraft.getMobEffectTextures().get(effects.get(i)));
                graphics.drawString(font, samples[i], effectX + 23, rowY + 6, 0xFFE7E9ED, false);
            }
            graphics.renderOutline(effectX - 2, effectY - 2, effectWidth + 4, effectHeight + 4,
                draggingWidget != null && draggingWidget.equals("effect_timers_lunar") ? 0xFFFFFFFF : 0xAFFFFC56);
        } else {
            int effectX = widgetX("effect_timers", width - 25, 25);
            int effectY = widgetY("effect_timers", 1, 25);
            graphics.fill(effectX - 1, effectY + 14, effectX + 23, effectY + 23, 0xB0000000);
            graphics.renderOutline(effectX - 1, effectY + 14, 24, 9, 0xFFFFC56E);
            graphics.drawCenteredString(font, "0:42", effectX + 11, effectY + 15, 0xFFFFFFFF);
            graphics.drawString(font, "POTION TIMERS", effectX - 52, effectY + 27, 0xFFB7C2D0, true);
        }

        int keysX = widgetX("keystrokes", 8, 68);
        int keysY = widgetY("keystrokes", Math.max(0, height - 84), 76);
        KeystrokesHudFeature.renderPreview(graphics, font, keysX, keysY);
        graphics.renderOutline(keysX - 2, keysY - 2, 72, 80,
            draggingWidget != null && draggingWidget.equals("keystrokes") ? 0xFFFFFFFF : 0xAFFFFC56);

        Minecraft minecraft = Minecraft.getInstance();
        for (int i = 0; i < SLOTS.length; i++) {
            EquipmentSlot slot = SLOTS[i];
            int x = ArmorHudLayout.x(slot, width);
            int y = ArmorHudLayout.y(slot, height);
            boolean dragging = slot == draggingSlot;
            graphics.drawString(font, LABELS[i], x, Math.max(1, y - 10),
                dragging ? 0xFFFFFFFF : 0xFFB7C2D0, false);
            ArmorHudFeature.drawInventorySlot(graphics, x, y);
            ItemStack stack = minecraft.player == null
                ? ItemStack.EMPTY : minecraft.player.getItemBySlot(slot);
            if (stack.isEmpty()) {
                graphics.drawCenteredString(font, "—", x + ArmorHudLayout.CELL_SIZE / 2, y + 6, 0xFF9AA5B4);
            } else {
                graphics.renderItem(stack, x + 2, y + 2);
                graphics.renderItemDecorations(font, stack, x + 2, y + 2);
                ArmorHudFeature.drawRemainingDurability(graphics, font, stack, x, y);
            }
            if (dragging) graphics.renderOutline(x, y, ArmorHudLayout.CELL_SIZE,
                ArmorHudLayout.CELL_SIZE, 0xFFFFFFFF);
        }

        String status = draggingSlot != null ? "MOVING " + label(draggingSlot)
            : draggingWidget != null ? "MOVING " + draggingWidget.toUpperCase(java.util.Locale.ROOT)
            : "DRAG BRAND · FPS · COORDINATES · CPS · POTIONS · KEYSTROKES · ARMOR";
        graphics.drawCenteredString(font, status, width / 2, height - 18, 0xFFFFD89A);
    }

    private void renderWidget(
        GuiGraphics graphics, String id, String label,
        int defaultX, int defaultY, int widgetWidth, int widgetHeight, int background
    ) {
        int x = widgetX(id, defaultX, widgetWidth);
        int y = widgetY(id, defaultY, widgetHeight);
        graphics.fill(x - 2, y - 2, x + widgetWidth, y + widgetHeight, background);
        graphics.renderOutline(x - 2, y - 2, widgetWidth + 2, widgetHeight + 2, 0xAFFFFC56);
        graphics.drawString(font, label, x, y + Math.max(0, (widgetHeight - 9) / 2), 0xFFFFFFFF, true);
        if (id.equals(draggingWidget)) {
            graphics.renderOutline(x - 3, y - 3, widgetWidth + 4, widgetHeight + 4, 0xFFFFFFFF);
        }
    }

    private int widgetX(String id, int defaultX, int widgetWidth) {
        return ArmorHudLayout.x(id, defaultX, width, widgetWidth);
    }

    private int widgetY(String id, int defaultY, int widgetHeight) {
        return ArmorHudLayout.y(id, defaultY, height, widgetHeight);
    }

    @Override
    public boolean mouseClicked(double mouseX, double mouseY, int button) {
        if (button != 0) return super.mouseClicked(mouseX, mouseY, button);

        int resetLeft = width - 139;
        if (mouseX >= resetLeft && mouseX <= resetLeft + 128 && mouseY >= 9 && mouseY <= 29) {
            ArmorHudLayout.resetAll(width, height);
            draggingWidget = null;
            draggingSlot = null;
            return true;
        }

        Minecraft minecraft = Minecraft.getInstance();
        int statsDefaultY = GlowstoneClient.isModuleEnabled("brand_hud") ? 31 : 8;
        HudWidget[] widgets = {
            new HudWidget("brand_hud", 6, 6, 106, 19),
            new HudWidget("fps", 8, statsDefaultY, 72, 12),
            new HudWidget("coordinates", 8, statsDefaultY + 11, 132, 12),
            new HudWidget("cps_counter", 8, 60, 156, 16),
            EffectTimersHudFeature.isHorizontal()
                ? new HudWidget("effect_timers_lunar", 8, Math.max(0, height / 2 - 30), 164, 60)
                : new HudWidget("effect_timers", width - 25, 1, 25, 25),
            new HudWidget("keystrokes", 8, Math.max(0, height - 84), 68, 76)
        };

        for (HudWidget widget : widgets) {
            int x = widgetX(widget.id, widget.defaultX, widget.width);
            int y = widgetY(widget.id, widget.defaultY, widget.height);
            int left = x - (widget.id.equals("effect_timers") ? 2 : 2);
            int top = y - 2;
            if (mouseX >= left && mouseX <= x + widget.width
                && mouseY >= top && mouseY <= y + widget.height) {
                draggingWidget = widget.id;
                draggingSlot = null;
                dragOffsetX = mouseX - x;
                dragOffsetY = mouseY - y;
                return true;
            }
        }

        for (EquipmentSlot slot : SLOTS) {
            int x = ArmorHudLayout.x(slot, width);
            int y = ArmorHudLayout.y(slot, height);
            if (mouseX >= x && mouseX <= x + ArmorHudLayout.CELL_SIZE
                && mouseY >= y && mouseY <= y + ArmorHudLayout.CELL_SIZE) {
                draggingSlot = slot;
                draggingWidget = null;
                dragOffsetX = mouseX - x;
                dragOffsetY = mouseY - y;
                return true;
            }
        }
        return super.mouseClicked(mouseX, mouseY, button);
    }

    @Override
    public boolean mouseDragged(double mouseX, double mouseY, int button, double dragX, double dragY) {
        if (button != 0) return super.mouseDragged(mouseX, mouseY, button, dragX, dragY);
        if (draggingSlot != null) {
            ArmorHudLayout.move(draggingSlot, (int) Math.round(mouseX - dragOffsetX),
                (int) Math.round(mouseY - dragOffsetY), width, height);
            return true;
        }
        if (draggingWidget != null) {
            HudWidget widget = widget(draggingWidget);
            ArmorHudLayout.move(draggingWidget, (int) Math.round(mouseX - dragOffsetX),
                (int) Math.round(mouseY - dragOffsetY), width, height, widget.width, widget.height);
            return true;
        }
        return super.mouseDragged(mouseX, mouseY, button, dragX, dragY);
    }

    @Override
    public boolean mouseReleased(double mouseX, double mouseY, int button) {
        if (button == 0 && (draggingSlot != null || draggingWidget != null)) {
            draggingSlot = null;
            draggingWidget = null;
            ArmorHudLayout.save();
            return true;
        }
        return super.mouseReleased(mouseX, mouseY, button);
    }

    @Override
    public void onClose() {
        ArmorHudLayout.save();
        minecraft.setScreen(null);
    }

    @Override
    public boolean isPauseScreen() { return false; }

    private static HudWidget widget(String id) {
        switch (id) {
            case "fps": return new HudWidget(id, 8, 31, 72, 12);
            case "coordinates": return new HudWidget(id, 8, 42, 132, 12);
            case "cps_counter": return new HudWidget(id, 8, 60, 156, 16);
            case "effect_timers": return new HudWidget(id, 0, 1, 25, 25);
            case "effect_timers_lunar": return new HudWidget(id, 8, 0, 164, 60);
            case "keystrokes": return new HudWidget(id, 8, 0, 68, 76);
            default: return new HudWidget("brand_hud", 6, 6, 106, 19);
        }
    }

    private static String label(EquipmentSlot slot) {
        switch (slot) {
            case HEAD: return "HEAD";
            case CHEST: return "CHEST";
            case LEGS: return "LEGS";
            case FEET: return "FEET";
            default: return "ARMOR";
        }
    }

    private static final class HudWidget {
        private final String id;
        private final int defaultX;
        private final int defaultY;
        private final int width;
        private final int height;

        private HudWidget(String id, int defaultX, int defaultY, int width, int height) {
            this.id = id;
            this.defaultX = defaultX;
            this.defaultY = defaultY;
            this.width = width;
            this.height = height;
        }
    }
}
