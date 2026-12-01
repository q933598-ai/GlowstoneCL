package ai.glowstone.client.screen;

import ai.glowstone.client.waypoint.WaypointManager;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;

import java.util.List;

/** Simple in-game waypoint manager. Add marks the current position; X removes an entry. */
public final class GlowstoneWaypointScreen extends Screen {
    private static final int PANEL_WIDTH = 340;
    private static final int PANEL_HEIGHT = 250;
    private int scrollOffset;

    public GlowstoneWaypointScreen() {
        super(Component.literal("Glowstone Waypoints"));
    }

    @Override
    public void renderBackground(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        graphics.fill(0, 0, width, height, 0xC9000000);
    }

    @Override
    public void render(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        super.render(graphics, mouseX, mouseY, partialTick);
        int left = (width - PANEL_WIDTH) / 2;
        int top = (height - PANEL_HEIGHT) / 2;
        graphics.fill(left, top, left + PANEL_WIDTH, top + PANEL_HEIGHT, 0xF0141A23);
        graphics.fill(left, top, left + PANEL_WIDTH, top + 2, 0xFFFFC56E);
        graphics.drawString(font, "GLOWSTONE  /  WAYPOINTS", left + 13, top + 12, 0xFFFFD89A, true);
        graphics.drawString(font, "Saved locally for each dimension", left + 13, top + 29, 0xFF9EADBF, true);

        int addTop = top + 50;
        graphics.fill(left + 12, addTop, left + PANEL_WIDTH - 12, addTop + 25, 0xFF2C3949);
        graphics.drawString(font, "+  ADD WAYPOINT AT CURRENT POSITION",
            left + 20, addTop + 8, 0xFFFFFFFF, true);

        List<WaypointManager.Waypoint> waypoints = WaypointManager.all();
        int listTop = top + 84;
        int visibleRows = 6;
        int listBottom = top + PANEL_HEIGHT - 25;
        graphics.enableScissor(left + 9, listTop, left + PANEL_WIDTH - 9, listBottom);
        for (int visible = 0; visible < visibleRows; visible++) {
            int index = scrollOffset + visible;
            if (index >= waypoints.size()) break;
            WaypointManager.Waypoint waypoint = waypoints.get(index);
            int rowY = listTop + visible * 24;
            graphics.fill(left + 12, rowY, left + PANEL_WIDTH - 12, rowY + 21, 0xFF202833);
            graphics.drawString(font, fit(waypoint.name(), PANEL_WIDTH - 150),
                left + 20, rowY + 3, 0xFFE9EDF2, true);
            String coordinates = String.format("%s  %.0f %.0f %.0f",
                waypoint.dimension(), waypoint.x(), waypoint.y(), waypoint.z());
            graphics.drawString(font, fit(coordinates, PANEL_WIDTH - 150),
                left + 20, rowY + 12, 0xFF8997A9, true);
            int removeLeft = left + PANEL_WIDTH - 43;
            graphics.fill(removeLeft, rowY + 3, removeLeft + 22, rowY + 19, 0xFF663A40);
            graphics.drawCenteredString(font, "X", removeLeft + 11, rowY + 7, 0xFFFFFFFF);
        }
        graphics.disableScissor();
        graphics.drawString(font, "F8 QUICK ADD  ·  SCROLL TO BROWSE  ·  ESC CLOSE",
            left + 13, top + PANEL_HEIGHT - 15, 0xFF9EADBF, true);
    }

    @Override
    public boolean mouseClicked(double mouseX, double mouseY, int button) {
        if (button != 0) return super.mouseClicked(mouseX, mouseY, button);
        int left = (width - PANEL_WIDTH) / 2;
        int top = (height - PANEL_HEIGHT) / 2;
        int addTop = top + 50;
        if (mouseX >= left + 12 && mouseX <= left + PANEL_WIDTH - 12
            && mouseY >= addTop && mouseY <= addTop + 25) {
            addCurrentWaypoint();
            return true;
        }

        int listTop = top + 84;
        for (int visible = 0; visible < 6; visible++) {
            int index = scrollOffset + visible;
            if (index >= WaypointManager.all().size()) break;
            int rowY = listTop + visible * 24;
            int removeLeft = left + PANEL_WIDTH - 43;
            if (mouseX >= removeLeft && mouseX <= removeLeft + 22
                && mouseY >= rowY + 3 && mouseY <= rowY + 19) {
                WaypointManager.remove(index);
                scrollOffset = Math.min(scrollOffset, Math.max(0, WaypointManager.all().size() - 6));
                return true;
            }
        }
        return super.mouseClicked(mouseX, mouseY, button);
    }

    @Override
    public boolean mouseScrolled(double mouseX, double mouseY, double horizontalAmount, double verticalAmount) {
        int maximum = Math.max(0, WaypointManager.all().size() - 6);
        scrollOffset = Math.max(0, Math.min(maximum, scrollOffset + (verticalAmount < 0 ? 1 : -1)));
        return true;
    }

    private void addCurrentWaypoint() {
        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.player == null || minecraft.level == null) return;
        BlockPos position = minecraft.player.blockPosition();
        WaypointManager.add(WaypointManager.nextDefaultName(),
            minecraft.level.dimension().location().toString(),
            position.getX(), position.getY(), position.getZ());
    }

    @Override
    public void onClose() {
        minecraft.setScreen(null);
    }

    @Override
    public boolean isPauseScreen() {
        return false;
    }

    private String fit(String value, int maxWidth) {
        String result = value;
        while (!result.isEmpty() && font.width(result) > maxWidth) {
            result = result.substring(0, result.length() - 1);
        }
        return result.length() < value.length() ? result + "…" : result;
    }
}
