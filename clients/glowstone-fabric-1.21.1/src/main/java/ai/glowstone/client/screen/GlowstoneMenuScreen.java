package ai.glowstone.client.screen;

import ai.glowstone.client.GlowstoneClient;
import ai.glowstone.client.config.GlowstoneConfig;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.setting.Setting;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

import java.util.List;

/**
 * Compact in-game Glowstone ClickGUI. Right Shift opens and closes this screen.
 */
public final class GlowstoneMenuScreen extends Screen {
    private static final int PREFERRED_PANEL_WIDTH = 420;
    private static final int PREFERRED_PANEL_HEIGHT = 352;
    private static final int ROW_HEIGHT = 20;

    private String selectedModuleId = "brand_hud";

    public GlowstoneMenuScreen() {
        super(Component.literal("Glowstone Client"));
    }

    @Override
    public void renderBackground(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        graphics.fill(0, 0, width, height, 0xC9000000);
    }

    @Override
    public void render(GuiGraphics graphics, int mouseX, int mouseY, float partialTick) {
        super.render(graphics, mouseX, mouseY, partialTick);

        int panelWidth = panelWidth();
        int panelHeight = panelHeight();
        int panelX = panelX();
        int panelY = panelY();
        int panelRight = panelX + panelWidth;
        int panelBottom = panelY + panelHeight;

        graphics.fill(panelX, panelY, panelRight, panelBottom, 0xF0141A23);
        graphics.fill(panelX, panelY, panelRight, panelY + 2, 0xFFFFC56E);
        graphics.fill(panelX, panelY + 36, panelRight, panelY + 37, 0xFF394657);

        graphics.drawString(font, Component.literal("GLOWSTONE"), panelX + 13, panelY + 11, 0xFFFFD89A, true);
        graphics.drawString(font, Component.literal("CLICKGUI  /  1.21.1"), panelX + 99, panelY + 12, 0xFF9EADBF, true);
        String closeHint = "RIGHT SHIFT  ·  CLOSE";
        graphics.drawString(
            font,
            Component.literal(closeHint),
            panelRight - font.width(closeHint) - 12,
            panelY + 12,
            0xFFB7C2D0,
            true
        );

        int leftX = panelX + 12;
        int leftWidth = Math.min(142, panelWidth - 24);
        int rightX = leftX + leftWidth + 12;
        int rightWidth = Math.max(1, panelRight - 12 - rightX);
        int rowsTop = panelY + 57;

        graphics.drawString(font, Component.literal("MODULES"), leftX, panelY + 44, 0xFFFFD89A, true);
        graphics.drawString(font, Component.literal("SETTINGS"), rightX, panelY + 44, 0xFFFFD89A, true);

        List<ClientModule> modules = GlowstoneClient.features().modules();
        for (int index = 0; index < modules.size(); index++) {
            ClientModule module = modules.get(index);
            int rowY = rowsTop + index * ROW_HEIGHT;
            if (rowY + ROW_HEIGHT > panelBottom - 22) {
                break;
            }

            boolean selected = module.id().equals(selectedModuleId);
            graphics.fill(leftX, rowY, leftX + leftWidth, rowY + ROW_HEIGHT - 1,
                selected ? 0xFF2C3949 : 0xFF202833);
            graphics.fill(leftX, rowY, leftX + 2, rowY + ROW_HEIGHT - 1,
                selected ? 0xFFFFC56E : 0xFF455264);

            String moduleName = fitText(module.displayName(), font, leftWidth - 52);
            graphics.drawString(font, Component.literal(moduleName), leftX + 8, rowY + 6,
                selected ? 0xFFFFFFFF : 0xFFE2E8F0, true);

            int badgeLeft = leftX + leftWidth - 37;
            graphics.fill(badgeLeft, rowY + 3, badgeLeft + 31, rowY + 17,
                module.isEnabled() ? 0xFF286044 : 0xFF663A40);
            graphics.drawString(font, module.isEnabled() ? "ON" : "OFF",
                badgeLeft + 8, rowY + 6, 0xFFFFFFFF, true);
        }

        ClientModule selected = selectedModule(modules);
        if (selected == null) {
            graphics.drawString(font, Component.literal("No modules registered."), rightX, rowsTop + 3, 0xFF9EADBF, true);
        } else {
            graphics.drawString(
                font,
                Component.literal(fitText(selected.displayName(), font, rightWidth)),
                rightX,
                rowsTop + 2,
                0xFFFFFFFF,
                true
            );
            graphics.drawString(
                font,
                Component.literal(fitText(selected.description(), font, rightWidth)),
                rightX,
                rowsTop + 16,
                0xFF9EADBF,
                true
            );

            int settingY = rowsTop + 42;
            int settingIndex = 0;
            for (Setting<?> setting : selected.settings().all()) {
                int rowY = settingY + settingIndex * 26;
                if (rowY + 22 > panelBottom - 22) {
                    break;
                }

                graphics.fill(rightX, rowY, rightX + rightWidth, rowY + 22, 0xFF202833);
                String settingName = fitText(setting.displayName(), font, Math.max(1, rightWidth - 66));
                String value;
                if (setting.id().equals("highlight_color")) {
                    value = ai.glowstone.client.feature.AppleSkinHudFeature.colorName((Integer) setting.value());
                } else if (setting.id().equals("item_glint_color")) {
                    value = ai.glowstone.client.feature.EnchantmentGlowFeature.colorName((Integer) setting.value());
                } else if (setting.id().equals("armor_glint_color")) {
                    value = ai.glowstone.client.feature.EnchantmentGlowFeature.colorName((Integer) setting.value());
                } else if (setting.id().equals("hud_mode")) {
                    value = ai.glowstone.client.feature.EffectTimersHudFeature.modeName((Integer) setting.value());
                } else if (setting.id().equals("display_mode")) {
                    value = ai.glowstone.client.feature.CpsHudFeature.displayModeName((Integer) setting.value());
                } else if (setting.id().equals("glint_intensity")) {
                    value = ai.glowstone.client.feature.EnchantmentGlowFeature.intensityName((Integer) setting.value());
                } else if (setting.id().equals("render_distance")) {
                    value = setting.value() + " blocks";
                } else {
                    value = String.valueOf(setting.value());
                }
                String fittedValue = fitText(value, font, Math.max(1, rightWidth - font.width(settingName) - 22));
                graphics.drawString(font, Component.literal(settingName), rightX + 7, rowY + 7, 0xFFE2E8F0, true);
                graphics.drawString(font, Component.literal(fittedValue),
                    rightX + rightWidth - font.width(fittedValue) - 7, rowY + 7, 0xFFFFC56E, true);
                settingIndex++;
            }

            if (settingIndex == 0) {
                graphics.drawString(font, Component.literal("No settings yet."), rightX, settingY + 4, 0xFF8594A7, true);
            }
        }

        graphics.fill(panelX + 12, panelBottom - 19, panelRight - 12, panelBottom - 18, 0xFF394657);
        graphics.drawString(
            font,
            Component.literal(fitText("CLICK MODULE: SELECT  ·  ON/OFF: TOGGLE  ·  CLICK SETTING: CHANGE", font, panelWidth - 26)),
            panelX + 13,
            panelBottom - 12,
            0xFF9EADBF,
            true
        );
    }

    @Override
    public boolean mouseClicked(double mouseX, double mouseY, int button) {
        if (button != 0) {
            return super.mouseClicked(mouseX, mouseY, button);
        }

        int panelX = panelX();
        int panelY = panelY();
        int panelWidth = panelWidth();
        int panelHeight = panelHeight();
        int panelRight = panelX + panelWidth;
        int panelBottom = panelY + panelHeight;
        int leftX = panelX + 12;
        int leftWidth = Math.min(142, panelWidth - 24);
        int rightX = leftX + leftWidth + 12;
        int rightWidth = Math.max(1, panelRight - 12 - rightX);
        int rowsTop = panelY + 57;

        List<ClientModule> modules = GlowstoneClient.features().modules();
        for (int index = 0; index < modules.size(); index++) {
            ClientModule module = modules.get(index);
            int rowY = rowsTop + index * ROW_HEIGHT;
            if (rowY + ROW_HEIGHT > panelBottom - 22) {
                break;
            }
            if (inside(mouseX, mouseY, leftX, rowY, leftX + leftWidth, rowY + ROW_HEIGHT - 1)) {
                selectedModuleId = module.id();
                if (mouseX >= leftX + leftWidth - 40) {
                    module.setEnabled(!module.isEnabled());
                    GlowstoneConfig.save(GlowstoneClient.features());
                }
                return true;
            }
        }

        ClientModule selected = selectedModule(modules);
        if (selected != null) {
            int settingY = rowsTop + 42;
            int index = 0;
            for (Setting<?> setting : selected.settings().all()) {
                int rowY = settingY + index * 26;
                if (rowY + 22 > panelBottom - 22) {
                    break;
                }
                if (inside(mouseX, mouseY, rightX, rowY, rightX + rightWidth, rowY + 22)) {
                    cycleSetting(setting);
                    GlowstoneConfig.save(GlowstoneClient.features());
                    return true;
                }
                index++;
            }
        }

        return super.mouseClicked(mouseX, mouseY, button);
    }

    private int panelWidth() {
        return Math.max(220, Math.min(PREFERRED_PANEL_WIDTH, width - 16));
    }

    private int panelHeight() {
        return Math.max(160, Math.min(PREFERRED_PANEL_HEIGHT, height - 16));
    }

    private int panelX() {
        return (width - panelWidth()) / 2;
    }

    private int panelY() {
        return (height - panelHeight()) / 2;
    }

    private ClientModule selectedModule(List<ClientModule> modules) {
        for (ClientModule module : modules) {
            if (module.id().equals(selectedModuleId)) {
                return module;
            }
        }
        return modules.isEmpty() ? null : modules.get(0);
    }

    private static String fitText(String value, Font font, int maxWidth) {
        if (maxWidth <= 0) {
            return "";
        }
        String fitted = value;
        while (!fitted.isEmpty() && font.width(fitted) > maxWidth) {
            fitted = fitted.substring(0, fitted.length() - 1);
        }
        return fitted.length() < value.length() ? fitted + "…" : fitted;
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
            int next;
            if (setting.id().equals("hud_mode")) {
                next = (value + 1) % ai.glowstone.client.feature.EffectTimersHudFeature.modeCount();
            } else if (setting.id().equals("highlight_color")) {
                next = (value + 1) % ai.glowstone.client.feature.AppleSkinHudFeature.colorCount();
            } else if (setting.id().equals("item_glint_color")
                || setting.id().equals("armor_glint_color")) {
                next = (value + 1) % ai.glowstone.client.feature.EnchantmentGlowFeature.COLORS.length;
            } else if (setting.id().equals("display_mode")) {
                next = (value + 1) % 4;
            } else if (setting.id().equals("glint_intensity")) {
                next = (value + 1) % 5;
            } else if (setting.id().equals("render_distance")) {
                int[] ranges = {256, 512, 1024, 2048, 4096};
                int index = 0;
                for (int i = 0; i < ranges.length; i++) {
                    if (ranges[i] == value) {
                        index = i;
                        break;
                    }
                }
                next = ranges[(index + 1) % ranges.length];
            } else {
                next = value >= 100 ? 0 : Math.min(100, value + 10);
            }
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
