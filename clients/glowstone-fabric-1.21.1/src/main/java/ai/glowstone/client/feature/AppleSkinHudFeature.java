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

/** AppleSkin-style hunger and saturation overlays drawn directly on vanilla food icons. */
public final class AppleSkinHudFeature extends ClientModule {
    private static final int[] HIGHLIGHT_COLORS = {
        0xFF72DDA5, 0xFF62D9E8, 0xFF6D9CFF, 0xFFB58AFF, 0xFFFFC56E, 0xFFFF7788
    };
    private static final String[] COLOR_NAMES = {"Mint", "Cyan", "Blue", "Purple", "Gold", "Rose"};
    private static AppleSkinHudFeature instance;

    private final Setting<Boolean> showSaturation = new Setting<Boolean>(
        "show_saturation", "Show saturation",
        "Shows saturation markers inside the vanilla food icons.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Boolean> showFoodPreview = new Setting<Boolean>(
        "show_food_preview", "Show food preview",
        "Draws a clear outline around the food icons restored by the held item.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Integer> highlightColor = new Setting<Integer>(
        "highlight_color", "Food highlight color",
        "Changes the outline color drawn around food icons.",
        0, SettingCodecs.INTEGER, value -> value >= 0 && value < HIGHLIGHT_COLORS.length
    );

    public AppleSkinHudFeature() {
        super("appleskin_hud", "AppleSkin HUD",
            "Outlines restored hunger icons and overlays saturation on the vanilla food bar.",
            FeatureCategory.HUD, true);
        registerSetting(showSaturation);
        registerSetting(showFoodPreview);
        registerSetting(highlightColor);
        instance = this;
    }

    public static int highlightColor(int preset) {
        return HIGHLIGHT_COLORS[Math.max(0, Math.min(HIGHLIGHT_COLORS.length - 1, preset))];
    }

    public static String colorName(int preset) {
        return COLOR_NAMES[Math.max(0, Math.min(COLOR_NAMES.length - 1, preset))];
    }

    /** Called at the tail of Gui.renderFood, after Minecraft has drawn its original icons. */
    public static void renderFoodOverlay(GuiGraphics graphics, Player player, int top, int right) {
        AppleSkinHudFeature feature = instance;
        if (feature != null && feature.isEnabled() && player != null) {
            feature.renderOverlay(graphics, player, top, right);
        }
    }

    private void renderOverlay(GuiGraphics graphics, Player player, int top, int right) {
        int foodLevel = player.getFoodData().getFoodLevel();
        int accent = highlightColor.value();

        if (showSaturation.value()) {
            float saturation = Math.max(0.0F,
                Math.min(20.0F, player.getFoodData().getSaturationLevel()));
            for (int index = 0; index < 10; index++) {
                float amount = Math.max(0.0F, Math.min(1.0F, saturation / 2.0F - index));
                if (amount <= 0.0F) continue;

                int x = right - 9 - index * 8;
                int width = Math.max(1, Math.round(7.0F * amount));
                // A tiny colored marker remains inside each vanilla shank.
                graphics.fill(x + 1, top + 7, x + 1 + width, top + 9,
                    withAlpha(accent, 0xB8));
            }

        }

        if (!showFoodPreview.value()) return;

        ItemStack held = player.getMainHandItem();
        FoodProperties food = held.get(DataComponents.FOOD);
        if (food == null || food.nutrition() <= 0
            || (foodLevel >= 20 && !food.canAlwaysEat())) return;

        int restoredFood = Math.min(20, foodLevel + food.nutrition());
        if (restoredFood <= foodLevel) return;

        int firstIcon = foodLevel / 2;
        int lastIconExclusive = (restoredFood + 1) / 2;
        for (int index = firstIcon; index < lastIconExclusive; index++) {
            int x = right - 9 - index * 8;
            drawIconOutline(graphics, x, top, accent);
        }
    }

    private static void drawIconOutline(GuiGraphics graphics, int x, int y, int color) {
        // Draw a bright frame just outside the full 9x9 food sprite.
        int outline = withAlpha(color, 0xFF);
        graphics.renderOutline(x - 1, y - 1, 11, 11, outline);
    }

    private static int withAlpha(int color, int alpha) {
        return (alpha << 24) | (color & 0x00FFFFFF);
    }

    @Override
    protected void onInitialize() {
        // Food overlays are injected after Minecraft renders the vanilla food bar.
    }
}
