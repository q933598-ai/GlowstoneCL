package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.item.ItemStack;

/** AppleSkin-style saturation reserve outlines and animated food restoration preview. */
public final class AppleSkinHudFeature extends ClientModule {
    private static final int[] HIGHLIGHT_COLORS = {
        0xFFFF5252, 0xFFFFA52E, 0xFFFFD34D, 0xFF72DDA5, 0xFF62D9E8, 0xFFB58AFF
    };
    private static final String[] COLOR_NAMES = {"Red", "Orange", "Gold", "Mint", "Cyan", "Purple"};
    private static final int SATURATION_COLOR = 0xFFFFC84B;
    private static AppleSkinHudFeature instance;

    private final Setting<Boolean> showSaturation = new Setting<Boolean>(
        "show_saturation", "Show saturation",
        "Draws golden outlines around the hunger icons backed by hidden saturation.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Boolean> showFoodPreview = new Setting<Boolean>(
        "show_food_preview", "Show food preview",
        "Flashes the hunger icons and partial fill that the held food would restore.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Integer> highlightColor = new Setting<Integer>(
        "highlight_color", "Food preview color",
        "Changes the animated restoration preview color.",
        0, SettingCodecs.INTEGER, value -> value >= 0 && value < HIGHLIGHT_COLORS.length
    );

    public AppleSkinHudFeature() {
        super("appleskin_hud", "AppleSkin HUD",
            "Visualizes stored saturation and the exact hunger restored by held food.",
            FeatureCategory.HUD, true);
        registerSetting(showSaturation);
        registerSetting(showFoodPreview);
        registerSetting(highlightColor);
        instance = this;
    }

    public static String colorName(int preset) {
        return COLOR_NAMES[Math.max(0, Math.min(COLOR_NAMES.length - 1, preset))];
    }

    public static int colorCount() {
        return HIGHLIGHT_COLORS.length;
    }

    /** Called at the tail of Gui.renderFood, after Minecraft has drawn its original icons. */
    public static void renderFoodOverlay(GuiGraphics graphics, Player player, int top, int right) {
        AppleSkinHudFeature feature = instance;
        if (feature != null && feature.isEnabled() && player != null) {
            feature.renderOverlay(graphics, player, top, right);
        }
    }

    private void renderOverlay(GuiGraphics graphics, Player player, int top, int right) {
        int foodLevel = Math.max(0, Math.min(20, player.getFoodData().getFoodLevel()));
        float currentSaturation = Math.max(0.0F,
            Math.min(20.0F, player.getFoodData().getSaturationLevel()));

        ItemStack held = player.getMainHandItem();
        FoodProperties food = held.get(DataComponents.FOOD);
        if (food == null) {
            held = player.getOffhandItem();
            food = held.get(DataComponents.FOOD);
        }

        int restoredFood = foodLevel;
        float previewSaturation = currentSaturation;
        if (showFoodPreview.value() && food != null && food.nutrition() > 0
            && (foodLevel < 20 || food.canAlwaysEat())) {
            restoredFood = Math.min(20, foodLevel + food.nutrition());
            previewSaturation = Math.min(restoredFood, currentSaturation
                + food.nutrition() * food.saturation() * 2.0F);
        }

        if (showSaturation.value()) {
            float saturationToShow = showFoodPreview.value() ? previewSaturation : currentSaturation;
            for (int index = 0; index < 10; index++) {
                float amount = Math.max(0.0F, Math.min(1.0F, saturationToShow / 2.0F - index));
                if (amount <= 0.0F) continue;
                int x = right - 9 - index * 8;
                drawSaturationOutline(graphics, x, top, amount);
            }
        }

        if (!showFoodPreview.value() || restoredFood <= foodLevel) return;

        double pulse = 0.5 + 0.5 * Math.sin(System.currentTimeMillis() / 170.0);
        int alpha = 0x70 + (int) Math.round(pulse * 0x70);
        int color = HIGHLIGHT_COLORS[Math.max(0,
            Math.min(HIGHLIGHT_COLORS.length - 1, highlightColor.value()))];

        for (int index = 0; index < 10; index++) {
            int iconStart = index * 2;
            int alreadyFull = Math.max(0, Math.min(2, foodLevel - iconStart));
            int filledAfterEating = Math.max(0, Math.min(2, restoredFood - iconStart));
            int amount = filledAfterEating - alreadyFull;
            if (amount <= 0) continue;

            float fraction = amount / 2.0F;
            int x = right - 9 - index * 8;
            drawFoodPreview(graphics, x, top, fraction, color, alpha);
        }
    }

    private static void drawSaturationOutline(GuiGraphics graphics, int x, int y, float amount) {
        int alpha = amount >= 0.99F ? 0xF5 : 0xB0 + Math.round(amount * 0x40);
        int color = (alpha << 24) | (SATURATION_COLOR & 0x00FFFFFF);
        if (amount >= 0.99F) {
            graphics.renderOutline(x, y, 9, 9, color);
        } else {
            int width = Math.max(1, Math.round(7.0F * amount));
            graphics.fill(x + 1, y + 1, x + 1 + width, y + 2, color);
            graphics.fill(x + 1, y + 7, x + 1 + width, y + 8, color);
            graphics.fill(x + 1, y + 2, x + 2, y + 7, color);
        }
    }

    private static void drawFoodPreview(
        GuiGraphics graphics, int x, int y, float fraction, int color, int alpha
    ) {
        int fillAlpha = Math.max(0x20, Math.min(0xD0, alpha));
        int tinted = (fillAlpha << 24) | (color & 0x00FFFFFF);
        int fillWidth = Math.max(1, Math.round(7.0F * fraction));
        graphics.fill(x + 1, y + 1, x + 1 + fillWidth, y + 8, tinted);
        graphics.renderOutline(x, y, 9, 9, color);
        graphics.fill(x + 1, y + 1, x + 8, y + 2, 0xCCFFFFFF);
    }

    @Override
    protected void onInitialize() {
        // Food overlays are injected after Minecraft renders the vanilla food bar.
    }
}
