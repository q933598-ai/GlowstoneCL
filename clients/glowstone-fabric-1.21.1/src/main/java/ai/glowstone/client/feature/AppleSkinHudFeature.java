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

    /*
     * A 9x9 pixel silhouette of the hunger icon. Drawing only its edge pixels
     * keeps the saturation indicator on the meat icon itself instead of making
     * a yellow rectangular frame around the whole HUD slot.
     */
    private static final int[] FOOD_ICON_MASK = {
        0b000001100,
        0b000111100,
        0b001111110,
        0b011111111,
        0b011111110,
        0b001111100,
        0b000111000,
        0b001110000,
        0b011000000
    };

    private static AppleSkinHudFeature instance;

    private final Setting<Boolean> showSaturation = new Setting<Boolean>(
        "show_saturation", "Show saturation",
        "Draws a golden outline that follows the hunger icon and shows stored saturation.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Boolean> showFoodPreview = new Setting<Boolean>(
        "show_food_preview", "Show food preview",
        "Highlights the hunger icons and partial fill that the held food would restore.",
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
                int alpha = 0x35 + Math.round(amount * 0xC0);
                drawFoodIconOutline(graphics, x, top, SATURATION_COLOR, alpha);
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

            int x = right - 9 - index * 8;
            drawFoodIconOutline(graphics, x, top, color, alpha);
        }
    }

    private static void drawFoodIconOutline(GuiGraphics graphics, int x, int y, int color, int alpha) {
        int safeAlpha = Math.max(0x20, Math.min(0xFF, alpha));
        int tinted = (safeAlpha << 24) | (color & 0x00FFFFFF);

        for (int pixelY = 0; pixelY < FOOD_ICON_MASK.length; pixelY++) {
            for (int pixelX = 0; pixelX < 9; pixelX++) {
                if (!isFoodPixel(pixelX, pixelY)) continue;

                boolean edge = !isFoodPixel(pixelX - 1, pixelY)
                    || !isFoodPixel(pixelX + 1, pixelY)
                    || !isFoodPixel(pixelX, pixelY - 1)
                    || !isFoodPixel(pixelX, pixelY + 1);
                if (edge) {
                    graphics.fill(x + pixelX, y + pixelY,
                        x + pixelX + 1, y + pixelY + 1, tinted);
                }
            }
        }
    }

    private static boolean isFoodPixel(int x, int y) {
        if (x < 0 || x >= 9 || y < 0 || y >= FOOD_ICON_MASK.length) return false;
        return (FOOD_ICON_MASK[y] & (1 << (8 - x))) != 0;
    }

    @Override
    protected void onInitialize() {
        // Food overlays are injected after Minecraft renders the vanilla food bar.
    }
}
