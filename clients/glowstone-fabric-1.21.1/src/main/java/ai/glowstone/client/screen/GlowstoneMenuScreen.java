package ai.glowstone.client.screen;

import ai.glowstone.client.GlowstoneClient;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.setting.Setting;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

import java.util.List;

/**
 * Lightweight, dependency-free first iteration of the Glowstone ClickGUI.
 * Right Shift opens and closes this screen. Modules and their common settings
 * are read from Glowstone Core, not duplicated in the version adapter.
 */
public final class GlowstoneMenuScreen extends Screen {
    private static final int PANEL_WIDTH = 560;
    private static final int PANEL_HEIGHT = 340;
    private static final int ROW_HEIGHT = 32;

    private String selectedModuleId = "brand_hud";

    public GlowstoneMenuScreen() {
        super(Component.literal("Glowstone Client"));
    }

    @Override
    public void renderBackground(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        // The ClickGUI draws its own backdrop. Disable the vanilla panorama/blur
        // so it cannot cover the module panel or create the zoom-like effect.
    }

    @Override
    public void render(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        super.render(graphics, mouseX, mouseY, partialTick);
        graphics.fill(0, 0, width, height, 0xA0080C12);

        int panelX = (width - PANEL_WIDTH) / 2;
        int panelY = (height - PANEL_HEIGHT) / 2;
        int panelRight = panelX + PANEL_WIDTH;
        int panelBottom = panelY + PANEL_HEIGHT;

        graphics.fill(panelX, panelY, panelRight, panelBottom, 0xF011151D);
        graphics.fill(panelX, panelY, panelRight, panelY + 2, 0xFFE6B862);
        graphics.fill(panelX, panelY + 48, panelRight, panelY + 49, 0xFF303946);

        graphics.drawString(
            font,
            Component.literal("GLOWSTONE"),
            panelX + 20,
            panelY + 16,
            0xFFFFE6B0,
            true
        );
        graphics.drawString(
            font,
            Component.literal("CLIENT MENU  /  1.21.1 FABRIC"),
            panelX + 126,
            panelY + 17,
            0xFF9BA7B5,
            true
        );
        graphics.drawString(
            font,
            Component.literal("RIGHT SHIFT  ·  CLOSE"),
            panelRight - 150,
            panelY + 17,
            0xFF9BA7B5,
            true
        );

        int leftX = panelX + 18;
        int leftWidth = 238;
        int rightX = panelX + 276;
        int rightWidth = PANEL_WIDTH - 294;
        int rowsTop = panelY + 64;

        graphics.drawString(font, Component.literal("MODULES"), leftX, panelY + 54, 0xFFB7C0CC, true);
        graphics.drawString(font, Component.literal("SETTINGS"), rightX, panelY + 54, 0xFFB7C0CC, true);

        List<ClientModule> modules = GlowstoneClient.features().modules();
        for (int index = 0; index < modules.size(); index++) {
            ClientModule module = modules.get(index);
            int rowY = rowsTop + index * ROW_HEIGHT;
            boolean selected = module.id().equals(selectedModuleId);
            int rowColor = selected ? 0xFF29323F : 0xFF1A202A;
            graphics.fill(leftX, rowY, leftX + leftWidth, rowY + ROW_HEIGHT - 3, rowColor);
            graphics.drawString(
                font,
                Component.literal(module.displayName()),
                leftX + 9,
                rowY + 6,
                selected ? 0xFFFFE6B0 : 0xFFE9EDF2,
                true
            );
            graphics.drawString(
                font,
                Component.literal(module.category().name()),
                leftX + 9,
                rowY + 17,
                0xFF8290A0,
                true
            );

            int badgeColor = module.isEnabled() ? 0xFF315D4A : 0xFF4A3438;
            graphics.fill(leftX + leftWidth - 56, rowY + 7, leftX + leftWidth - 8, rowY + 22, badgeColor);
            graphics.drawString(
                font,
                Component.literal(module.isEnabled() ? "ON" : "OFF"),
                leftX + leftWidth - 45,
                rowY + 10,
                0xFFFFFFFF,
                true
            );
        }

        ClientModule selected = selectedModule(modules);
        if (selected == null) {
            graphics.drawString(
                font,
                Component.literal("Select a module to inspect its settings."),
                rightX,
                rowsTop + 4,
                0xFF9BA7B5,
                true
            );
        } else {
            graphics.drawString(
                font,
                Component.literal(selected.displayName()),
                rightX,
                rowsTop + 3,
                0xFFFFE6B0,
                true
            );
            graphics.drawString(
                font,
                Component.literal(selected.description()),
                rightX,
                rowsTop + 17,
                0xFF9BA7B5,
                true
            );

            int settingY = rowsTop + 48;
            int settingIndex = 0;
            for (Setting<?> setting : selected.settings().all()) {
                int rowY = settingY + settingIndex * 30;
                graphics.fill(rightX, rowY, rightX + rightWidth, rowY + 25, 0xFF1A202A);
                graphics.drawString(
                    font,
                    Component.literal(setting.displayName()),
                    rightX + 9,
                    rowY + 8,
                    0xFFE9EDF2,
                    true
                );
                String value = String.valueOf(setting.value());
                graphics.drawString(
                    font,
                    Component.literal(value + "  ›"),
                    rightX + rightWidth - font.width(value + "  ›") - 9,
                    rowY + 8,
                    0xFFE6B862,
                    true
                );
                settingIndex++;
            }

            if (settingIndex == 0) {
                graphics.drawString(
                    font,
                    Component.literal("No settings for this module yet."),
                    rightX,
                    settingY + 4,
                    0xFF8290A0,
                    true
                );
            }
        }

        graphics.fill(panelX + 18, panelBottom - 39, panelRight - 18, panelBottom - 38, 0xFF303946);
        graphics.drawString(
            font,
            Component.literal("Click a module to select it. Click its badge to toggle. Click a setting to change it."),
            panelX + 20,
            panelBottom - 26,
            0xFF9BA7B5,
            true
        );
    }

    @Override
    public boolean mouseClicked(double mouseX, double mouseY, int button) {
        if (button != 0) {
            return super.mouseClicked(mouseX, mouseY, button);
        }

        int panelX = (width - PANEL_WIDTH) / 2;
        int panelY = (height - PANEL_HEIGHT) / 2;
        int leftX = panelX + 18;
        int leftWidth = 238;
        int rightX = panelX + 276;
        int rightWidth = PANEL_WIDTH - 294;
        int rowsTop = panelY + 64;

        List<ClientModule> modules = GlowstoneClient.features().modules();
        for (int index = 0; index < modules.size(); index++) {
            ClientModule module = modules.get(index);
            int rowY = rowsTop + index * ROW_HEIGHT;
            if (inside(mouseX, mouseY, leftX, rowY, leftX + leftWidth, rowY + ROW_HEIGHT - 3)) {
                selectedModuleId = module.id();
                if (mouseX >= leftX + leftWidth - 62) {
                    module.setEnabled(!module.isEnabled());
                }
                return true;
            }
        }

        ClientModule selected = selectedModule(modules);
        if (selected != null) {
            int settingY = rowsTop + 48;
            int index = 0;
            for (Setting<?> setting : selected.settings().all()) {
                int rowY = settingY + index * 30;
                if (inside(mouseX, mouseY, rightX, rowY, rightX + rightWidth, rowY + 25)) {
                    cycleSetting(setting);
                    return true;
                }
                index++;
            }
        }

        return super.mouseClicked(mouseX, mouseY, button);
    }

    private ClientModule selectedModule(List<ClientModule> modules) {
        for (ClientModule module : modules) {
            if (module.id().equals(selectedModuleId)) {
                return module;
            }
        }
        return modules.isEmpty() ? null : modules.get(0);
    }

    private static boolean inside(double x, double y, int left, int top, int right, int bottom) {
        return x >= left && x <= right && y >= top && y <= bottom;
    }

    private static void cycleSetting(Setting<?> setting) {
        Object current = setting.value();
        if (current instanceof Boolean) {
            setBoolean(setting, !((Boolean) current));
        } else if (current instanceof Integer) {
            int value = (Integer) current;
            int next = value >= 100 ? 0 : Math.min(100, value + 10);
            setInteger(setting, next);
        }
    }

    @SuppressWarnings("unchecked")
    private static void setBoolean(Setting<?> setting, boolean value) {
        ((Setting<Boolean>) setting).setValue(value);
    }

    @SuppressWarnings("unchecked")
    private static void setInteger(Setting<?> setting, int value) {
        ((Setting<Integer>) setting).setValue(value);
    }

    @Override
    public void onClose() {
        minecraft.setScreen(null);
    }

    @Override
    public boolean isPauseScreen() {
        return false;
    }
}
