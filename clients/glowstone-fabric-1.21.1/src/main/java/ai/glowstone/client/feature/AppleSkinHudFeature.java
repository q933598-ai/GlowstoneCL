package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.item.ItemStack;

import java.util.Locale;

/** AppleSkin-inspired food, saturation and held-food preview with a selectable highlight tint. */
public final class AppleSkinHudFeature extends ClientModule {
    private static final int[] HIGHLIGHT_COLORS = {
        0xFF72DDA5, 0xFF62D9E8, 0xFF6D9CFF, 0xFFB58AFF, 0xFFFFC56E, 0xFFFF7788
    };
    private static final String[] COLOR_NAMES = {"Mint", "Cyan", "Blue", "Purple", "Gold", "Rose"};

    private final Setting<Boolean> showSaturation = new Setting<Boolean>(
        "show_saturation", "Show saturation", "Shows current food saturation and exhaustion.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Boolean> showFoodPreview = new Setting<Boolean>(
        "show_food_preview", "Show food preview",
        "Previews hunger and saturation restored by the food in your main hand.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Integer> highlightColor = new Setting<Integer>(
        "highlight_color", "Food highlight color", "Changes the color used for the held-food preview.",
        0, SettingCodecs.INTEGER, value -> value >= 0 && value < HIGHLIGHT_COLORS.length
    );

    public AppleSkinHudFeature() {
        super("appleskin_hud", "AppleSkin HUD",
            "Shows hunger, saturation and the nutrition preview of held food.",
            FeatureCategory.HUD, true);
        registerSetting(showSaturation);
        registerSetting(showFoodPreview);
        registerSetting(highlightColor);
    }

    public static int highlightColor(int preset) {
        return HIGHLIGHT_COLORS[Math.max(0, Math.min(HIGHLIGHT_COLORS.length - 1, preset))];
    }

    public static String colorName(int preset) {
        return COLOR_NAMES[Math.max(0, Math.min(COLOR_NAMES.length - 1, preset))];
    }

    @Override
    protected void onInitialize() {
        HudRenderCallback.EVENT.register((graphics, tickCounter) -> {
            if (!isEnabled()) return;
            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui) return;

            int x = 8;
            int y = minecraft.getWindow().getGuiScaledHeight() - 46;
            int panelWidth = 162;
            int highlight = highlightColor.value();
            int foodLevel = minecraft.player.getFoodData().getFoodLevel();
            float saturation = minecraft.player.getFoodData().getSaturationLevel();
            float exhaustion = minecraft.player.getFoodData().getExhaustionLevel();

            graphics.fill(x, y, x + panelWidth, y + 38, 0xA90B1018);
            graphics.fill(x, y, x + 2, y + 38, highlight);
            graphics.drawString(minecraft.font, "FOOD " + foodLevel + "/20", x + 8, y + 5, 0xFFF0F3F7, true);
            if (showSaturation.value()) {
                String stats = String.format(Locale.ROOT, "SAT %.1f  EXH %.1f", saturation, exhaustion);
                graphics.drawString(minecraft.font, stats, x + 77, y + 5, 0xFFB8C3D0, true);
            }

            int barX = x + 8;
            int barY = y + 20;
            int barWidth = panelWidth - 16;
            graphics.fill(barX, barY, barX + barWidth, barY + 5, 0xFF303945);
            int currentWidth = Math.round(barWidth * (foodLevel / 20.0F));
            if (currentWidth > 0) graphics.fill(barX, barY, barX + currentWidth, barY + 5, 0xFFE0A74E);

            if (showFoodPreview.value()) {
                ItemStack held = minecraft.player.getMainHandItem();
                FoodProperties food = held.get(DataComponents.FOOD);
                if (food != null) {
                    int previewFood = Math.min(20, foodLevel + food.nutrition());
                    int previewWidth = Math.round(barWidth * (previewFood / 20.0F));
                    if (previewWidth > currentWidth) {
                        graphics.fill(barX + currentWidth, barY, barX + previewWidth, barY + 5, highlight);
                    }
                    float saturationRestored = food.nutrition() * food.saturation() * 2.0F;
                    String preview = String.format(Locale.ROOT,
                        "HELD FOOD  +%d  ·  SAT +%.1f", food.nutrition(), saturationRestored);
                    graphics.drawString(minecraft.font, preview, x + 8, y + 28, highlight, true);
                } else {
                    graphics.drawString(minecraft.font, "HOLD FOOD TO PREVIEW",
                        x + 8, y + 28, 0xFF8592A3, true);
                }
            }
        });
    }
}
