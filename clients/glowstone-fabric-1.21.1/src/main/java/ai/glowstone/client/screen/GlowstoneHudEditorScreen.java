package ai.glowstone.client.screen;

import ai.glowstone.client.hud.ArmorHudLayout;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;

/**
 * Drag-and-drop editor. Each armor slot is an independent draggable widget.
 */
public final class GlowstoneHudEditorScreen extends Screen {
    private static final EquipmentSlot[] SLOTS = {
        EquipmentSlot.HEAD,
        EquipmentSlot.CHEST,
        EquipmentSlot.LEGS,
        EquipmentSlot.FEET
    };

    private static final String[] LABELS = {
        "HEAD",
        "CHEST",
        "LEGS",
        "FEET"
    };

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

        String title = "GLOWSTONE HUD EDITOR";
        graphics.drawCenteredString(font, title, width / 2, 14, 0xFFFFFFFF);
        graphics.drawCenteredString(
            font,
            "DRAG EACH ARMOR SLOT  ·  RELEASE TO SAVE  ·  ESC TO EXIT",
            width / 2,
            28,
            0xFFB7C2D0
        );

        Minecraft minecraft = Minecraft.getInstance();
        int screenWidth = minecraft.getWindow().getGuiScaledWidth();
        int screenHeight = minecraft.getWindow().getGuiScaledHeight();

        for (int index = 0; index < SLOTS.length; index++) {
            EquipmentSlot slot = SLOTS[index];
            int x = ArmorHudLayout.x(slot, screenWidth);
            int y = ArmorHudLayout.y(slot, screenHeight);
            boolean dragging = slot == draggingSlot;
            int edge = dragging ? 0xFFFFFFFF : 0xFF8392A6;

            graphics.drawString(font, LABELS[index], x, Math.max(1, y - 10),
                dragging ? 0xFFFFFFFF : 0xFFB7C2D0, false);
            graphics.fill(x, y, x + ArmorHudLayout.CELL_SIZE, y + ArmorHudLayout.CELL_SIZE,
                dragging ? 0xE52B3949 : 0xC9141B25);
            graphics.fill(x, y, x + ArmorHudLayout.CELL_SIZE, y + 1, edge);
            graphics.fill(x, y + ArmorHudLayout.CELL_SIZE - 1, x + ArmorHudLayout.CELL_SIZE,
                y + ArmorHudLayout.CELL_SIZE, edge);
            graphics.fill(x, y, x + 1, y + ArmorHudLayout.CELL_SIZE, edge);
            graphics.fill(x + ArmorHudLayout.CELL_SIZE - 1, y, x + ArmorHudLayout.CELL_SIZE,
                y + ArmorHudLayout.CELL_SIZE, edge);

            ItemStack stack = minecraft.player == null ? ItemStack.EMPTY : minecraft.player.getItemBySlot(slot);
            if (stack.isEmpty()) {
                graphics.drawCenteredString(font, "—", x + ArmorHudLayout.CELL_SIZE / 2,
                    y + 7, 0xFF7F8DA0);
            } else {
                graphics.renderItem(stack, x + 3, y + 3);
                graphics.renderItemDecorations(font, stack, x + 3, y + 3);
            }
        }

        String status = draggingSlot == null ? "MOVE THE CELLS TO YOUR PREFERRED POSITIONS" : "MOVING " + label(draggingSlot);
        graphics.drawCenteredString(font, status, width / 2, height - 20, 0xFFFFD89A);
    }

    @Override
    public boolean mouseClicked(double mouseX, double mouseY, int button) {
        if (button != 0) {
            return super.mouseClicked(mouseX, mouseY, button);
        }

        Minecraft minecraft = Minecraft.getInstance();
        int screenWidth = minecraft.getWindow().getGuiScaledWidth();
        int screenHeight = minecraft.getWindow().getGuiScaledHeight();

        for (EquipmentSlot slot : SLOTS) {
            int x = ArmorHudLayout.x(slot, screenWidth);
            int y = ArmorHudLayout.y(slot, screenHeight);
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
            int screenWidth = minecraft.getWindow().getGuiScaledWidth();
            int screenHeight = minecraft.getWindow().getGuiScaledHeight();
            ArmorHudLayout.move(
                draggingSlot,
                (int) Math.round(mouseX - dragOffsetX),
                (int) Math.round(mouseY - dragOffsetY),
                screenWidth,
                screenHeight
            );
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
    public boolean isPauseScreen() {
        return false;
    }

    private static String label(EquipmentSlot slot) {
        switch (slot) {
            case HEAD:
                return "HEAD";
            case CHEST:
                return "CHEST";
            case LEGS:
                return "LEGS";
            case FEET:
                return "FEET";
            default:
                return "ARMOR";
        }
    }
}
