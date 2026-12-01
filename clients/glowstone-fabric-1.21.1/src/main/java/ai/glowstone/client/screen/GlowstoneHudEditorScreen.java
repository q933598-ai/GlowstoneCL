package ai.glowstone.client.screen;

import ai.glowstone.client.feature.ArmorHudFeature;
import ai.glowstone.client.hud.ArmorHudLayout;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;

/** Drag-and-drop editor. Each armor slot is an independent draggable widget. */
public final class GlowstoneHudEditorScreen extends Screen {
    private static final EquipmentSlot[] SLOTS = {
        EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET
    };
    private static final String[] LABELS = {"HEAD", "CHEST", "LEGS", "FEET"};
    private EquipmentSlot draggingSlot;
    private double dragOffsetX;
    private double dragOffsetY;

    public GlowstoneHudEditorScreen() {
        super(Component.literal("Glowstone HUD Editor"));
    }

    @Override
    public void renderBackground(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        graphics.fill(0, 0, width, height, 0xA9000000);
    }

    @Override
    public void render(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        super.render(graphics, mouseX, mouseY, partialTick);
        graphics.drawCenteredString(font, "GLOWSTONE HUD EDITOR", width / 2, 14, 0xFFFFFFFF);
        graphics.drawCenteredString(font, "DRAG ARMOR SLOTS  ·  RELEASE TO SAVE  ·  ESC TO EXIT",
            width / 2, 28, 0xFFB7C2D0);

        Minecraft minecraft = Minecraft.getInstance();
        int sw = minecraft.getWindow().getGuiScaledWidth();
        int sh = minecraft.getWindow().getGuiScaledHeight();
        for (int i = 0; i < SLOTS.length; i++) {
            EquipmentSlot slot = SLOTS[i];
            int x = ArmorHudLayout.x(slot, sw);
            int y = ArmorHudLayout.y(slot, sh);
            boolean dragging = slot == draggingSlot;
            graphics.drawString(font, LABELS[i], x, Math.max(1, y - 10),
                dragging ? 0xFFFFFFFF : 0xFFB7C2D0, false);
            ArmorHudFeature.drawInventorySlot(graphics, x, y);
            ItemStack stack = minecraft.player == null ? ItemStack.EMPTY : minecraft.player.getItemBySlot(slot);
            if (stack.isEmpty()) {
                graphics.drawCenteredString(font, "—", x + ArmorHudLayout.CELL_SIZE / 2, y + 6, 0xFF9AA5B4);
            } else {
                graphics.renderItem(stack, x + 2, y + 2);
                graphics.renderItemDecorations(font, stack, x + 2, y + 2);
            }
            if (dragging) graphics.renderOutline(x, y, ArmorHudLayout.CELL_SIZE,
                ArmorHudLayout.CELL_SIZE, 0xFFFFFFFF);
        }
        String status = draggingSlot == null ? "MOVE THE CELLS TO YOUR PREFERRED POSITIONS" : "MOVING " + label(draggingSlot);
        graphics.drawCenteredString(font, status, width / 2, height - 20, 0xFFFFD89A);
    }

    @Override
    public boolean mouseClicked(double mouseX, double mouseY, int button) {
        if (button != 0) return super.mouseClicked(mouseX, mouseY, button);
        Minecraft minecraft = Minecraft.getInstance();
        int sw = minecraft.getWindow().getGuiScaledWidth();
        int sh = minecraft.getWindow().getGuiScaledHeight();
        for (EquipmentSlot slot : SLOTS) {
            int x = ArmorHudLayout.x(slot, sw);
            int y = ArmorHudLayout.y(slot, sh);
            if (mouseX >= x && mouseX <= x + ArmorHudLayout.CELL_SIZE
                && mouseY >= y && mouseY <= y + ArmorHudLayout.CELL_SIZE) {
                draggingSlot = slot;
                dragOffsetX = mouseX - x;
                dragOffsetY = mouseY - y;
                return true;
            }
        }
        return super.mouseClicked(mouseX, mouseY, button);
    }

    @Override
    public boolean mouseDragged(double mouseX, double mouseY, int button, double dragX, double dragY) {
        if (button == 0 && draggingSlot != null) {
            Minecraft minecraft = Minecraft.getInstance();
            ArmorHudLayout.move(draggingSlot, (int) Math.round(mouseX - dragOffsetX),
                (int) Math.round(mouseY - dragOffsetY),
                minecraft.getWindow().getGuiScaledWidth(), minecraft.getWindow().getGuiScaledHeight());
            return true;
        }
        return super.mouseDragged(mouseX, mouseY, button, dragX, dragY);
    }

    @Override
    public boolean mouseReleased(double mouseX, double mouseY, int button) {
        if (button == 0 && draggingSlot != null) {
            draggingSlot = null;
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

    private static String label(EquipmentSlot slot) {
        switch (slot) {
            case HEAD: return "HEAD";
            case CHEST: return "CHEST";
            case LEGS: return "LEGS";
            case FEET: return "FEET";
            default: return "ARMOR";
        }
    }
}
