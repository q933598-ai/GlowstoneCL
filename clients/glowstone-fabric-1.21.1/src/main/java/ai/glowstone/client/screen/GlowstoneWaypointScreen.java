package ai.glowstone.client.screen;

import ai.glowstone.client.waypoint.WaypointManager;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;

import java.util.List;
import java.util.Locale;

/** Waypoint creator and manager. F7 opens this screen; saved markers persist per instance. */
public final class GlowstoneWaypointScreen extends Screen {
    private static final int PANEL_WIDTH = 380;
    private static final int PANEL_HEIGHT = 320;
    private static final int ROW_HEIGHT = 24;
    private static final int VISIBLE_ROWS = 6;

    private int scrollOffset;
    private int selectedColorIndex = 2;
    private EditBox nameInput;

    public GlowstoneWaypointScreen() {
        super(Component.literal("Glowstone Waypoints"));
    }

    @Override
    protected void init() {
        super.init();
        int left = (width - panelWidth()) / 2;
        int top = (height - PANEL_HEIGHT) / 2;
        int contentWidth = panelWidth() - 24;

        nameInput = new EditBox(font, left + 12, top + 50, Math.max(90, contentWidth - 142), 20,
            Component.literal("Waypoint name"));
        nameInput.setMaxLength(32);
        nameInput.setValue(WaypointManager.nextDefaultName());
        addRenderableWidget(nameInput);

        Button colorButton = Button.builder(
            Component.literal("COLOR: " + WaypointManager.colorName(selectedColorIndex)),
            button -> {
                selectedColorIndex = (selectedColorIndex + 1) % WaypointManager.colorCount();
                button.setMessage(Component.literal("COLOR: "
                    + WaypointManager.colorName(selectedColorIndex)));
            }
        ).bounds(left + 12 + Math.max(90, contentWidth - 142) + 8, top + 50, 134, 20).build();
        addRenderableWidget(colorButton);

        Button saveButton = Button.builder(
            Component.literal("SAVE WAYPOINT AT CURRENT POSITION"),
            button -> addCurrentWaypoint()
        ).bounds(left + 12, top + 76, contentWidth, 22).build();
        addRenderableWidget(saveButton);
        setInitialFocus(nameInput);
    }

    @Override
    public void renderBackground(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        graphics.fill(0, 0, width, height, 0xC9000000);
    }

    @Override
    public void render(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        int panelWidth = panelWidth();
        int left = (width - panelWidth) / 2;
        int top = (height - PANEL_HEIGHT) / 2;
        int right = left + panelWidth;

        graphics.fill(left, top, right, top + PANEL_HEIGHT, 0xF0141A23);
        graphics.fill(left, top, right, top + 2, 0xFFFFC56E);
        graphics.drawString(font, "GLOWSTONE  /  WAYPOINTS", left + 13, top + 12, 0xFFFFD89A, true);
        graphics.drawString(font, "Create a named marker, choose its color, and save it",
            left + 13, top + 29, 0xFF9EADBF, true);

        graphics.drawString(font, "NAME", left + 13, top + 42, 0xFFB7C2D0, true);
        graphics.drawString(font, "SAVED WAYPOINTS", left + 13, top + 105, 0xFFFFD89A, true);

        List<WaypointManager.Waypoint> waypoints = WaypointManager.all();
        int listTop = top + 119;
        int listBottom = top + PANEL_HEIGHT - 25;
        graphics.enableScissor(left + 9, listTop, right - 9, listBottom);
        for (int visible = 0; visible < VISIBLE_ROWS; visible++) {
            int index = scrollOffset + visible;
            if (index >= waypoints.size()) break;

            WaypointManager.Waypoint waypoint = waypoints.get(index);
            int rowY = listTop + visible * ROW_HEIGHT;
            graphics.fill(left + 12, rowY, right - 12, rowY + ROW_HEIGHT - 2, 0xFF202833);
            graphics.fill(left + 19, rowY + 7, left + 27, rowY + 15, waypoint.color());
            graphics.drawString(font, fit(waypoint.name(), PANEL_WIDTH - 100),
                left + 34, rowY + 3, 0xFFE9EDF2, true);

            String coordinates = String.format(Locale.ROOT, "%.0f  %.0f  %.0f",
                waypoint.x(), waypoint.y(), waypoint.z());
            graphics.drawString(font, fit(coordinates, PANEL_WIDTH - 150),
                left + 34, rowY + 13, 0xFF8997A9, true);

            int removeLeft = right - 43;
            graphics.fill(removeLeft, rowY + 4, removeLeft + 22, rowY + 20, 0xFF663A40);
            graphics.drawCenteredString(font, "X", removeLeft + 11, rowY + 8, 0xFFFFFFFF);
        }
        graphics.disableScissor();

        if (waypoints.isEmpty()) {
            graphics.drawString(font, "No waypoints yet. Create one above.",
                left + 16, listTop + 8, 0xFF8997A9, true);
        }

        graphics.drawString(font, "F7 OPEN  ·  F8 QUICK ADD  ·  SCROLL TO BROWSE  ·  ESC CLOSE",
            left + 13, top + PANEL_HEIGHT - 15, 0xFF9EADBF, true);

        // Widgets are rendered last so the panel background never covers the name field or buttons.
        super.render(graphics, mouseX, mouseY, partialTick);
    }

    @Override
    public boolean mouseClicked(double mouseX, double mouseY, int button) {
        if (button == 0) {
            int left = (width - panelWidth()) / 2;
            int right = left + panelWidth();
            int top = (height - PANEL_HEIGHT) / 2;
            int listTop = top + 119;

            for (int visible = 0; visible < VISIBLE_ROWS; visible++) {
                int index = scrollOffset + visible;
                if (index >= WaypointManager.all().size()) break;
                int rowY = listTop + visible * ROW_HEIGHT;
                int removeLeft = right - 43;
                if (mouseX >= removeLeft && mouseX <= removeLeft + 22
                    && mouseY >= rowY + 4 && mouseY <= rowY + 20) {
                    WaypointManager.remove(index);
                    scrollOffset = Math.min(scrollOffset,
                        Math.max(0, WaypointManager.all().size() - VISIBLE_ROWS));
                    return true;
                }
            }
        }
        return super.mouseClicked(mouseX, mouseY, button);
    }

    @Override
    public boolean mouseScrolled(
        double mouseX, double mouseY, double horizontalAmount, double verticalAmount
    ) {
        int maximum = Math.max(0, WaypointManager.all().size() - VISIBLE_ROWS);
        scrollOffset = Math.max(0,
            Math.min(maximum, scrollOffset + (verticalAmount < 0 ? 1 : -1)));
        return true;
    }

    private void addCurrentWaypoint() {
        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.player == null || minecraft.level == null) return;

        BlockPos position = minecraft.player.blockPosition();
        WaypointManager.Waypoint waypoint = WaypointManager.add(
            nameInput.getValue(),
            minecraft.level.dimension().location().toString(),
            position.getX(), position.getY(), position.getZ(),
            WaypointManager.colorValue(selectedColorIndex)
        );
        if (waypoint == null) {
            minecraft.player.displayClientMessage(
                Component.literal("Waypoint limit reached (100)."), true);
            return;
        }

        minecraft.player.displayClientMessage(
            Component.literal("Waypoint saved: " + waypoint.name()), true);
        nameInput.setValue(WaypointManager.nextDefaultName());
        scrollOffset = Math.max(0, WaypointManager.all().size() - VISIBLE_ROWS);
    }

    @Override
    public void onClose() {
        minecraft.setScreen(null);
    }

    @Override
    public boolean isPauseScreen() {
        return false;
    }

    private int panelWidth() {
        return Math.max(220, Math.min(PANEL_WIDTH, width - 16));
    }

    private String fit(String value, int maxWidth) {
        String result = value;
        while (!result.isEmpty() && font.width(result) > maxWidth) {
            result = result.substring(0, result.length() - 1);
        }
        return result.length() < value.length() ? result + "…" : result;
    }
}
