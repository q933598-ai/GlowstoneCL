package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import com.mojang.blaze3d.systems.RenderSystem;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.item.ItemStack;

/** AppleSkin-compatible saturation and food preview HUD, integrated into Glowstone Client. */
public final class AppleSkinHudFeature extends ClientModule {
    private static final ResourceLocation APPLESKIN_ICONS =
        ResourceLocation.fromNamespaceAndPath("glowstone", "textures/appleskin_icons.png");
    private static final int[] COLORS = {
        0xFFFF5252, 0xFFFFA52E, 0xFFFFD166, 0xFF72DDA5,
        0xFF62D9E8, 0xFF6FA8FF, 0xFFB58AFF, 0xFFFF83C3
    };
    private static final String[] COLOR_NAMES = {
        "Red", "Orange", "Gold", "Mint", "Cyan", "Blue", "Purple", "Pink"
    };
    private static final int[] FOOD_ICON_MASK = {
        0b000001100, 0b000111100, 0b001111110,
        0b011111111, 0b011111110, 0b001111100,
        0b000111000, 0b001110000, 0b011000000
    };

    private static AppleSkinHudFeature instance;

    private final Setting<Boolean> showSaturation = new Setting<Boolean>(
        "show_saturation", "Show saturation",
        "Shows the current saturation reserve using the original AppleSkin icon sheet.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Boolean> showFoodPreview = new Setting<Boolean>(
        "show_food_preview", "Show food preview",
        "Previews the food and saturation restored by the item in your hand.",
        true, SettingCodecs.BOOLEAN
    );
    private final Setting<Integer> highlightColor = new Setting<Integer>(
        "highlight_color", "Saturation color",
        "Changes the color tint of the AppleSkin saturation overlay and food preview.",
        2, SettingCodecs.INTEGER, value -> value >= 0 && value < COLORS.length
    );

    public AppleSkinHudFeature() {
        super("appleskin_hud", "AppleSkin HUD",
            "AppleSkin saturation and held-food preview, built into Glowstone Client.",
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
        return COLORS.length;
    }

    /** Compatibility methods kept for older integrations; AppleSkin is no longer a runtime dependency. */
    public static int saturationTint() {
        AppleSkinHudFeature feature = instance;
        return feature == null ? COLORS[2]
            : COLORS[Math.max(0, Math.min(COLORS.length - 1, feature.highlightColor.value()))];
    }

    public static float saturationAlpha(float vanillaAlpha) {
        return instance == null || !instance.isEnabled() || !instance.showSaturation.value()
            ? 0.0F : vanillaAlpha;
    }

    /** Called at the tail of Gui.renderFood after Minecraft has drawn its original food icons. */
    public static void renderFoodOverlay(GuiGraphics graphics, Player player, int top, int right) {
        // Let the bundled AppleSkin mod render its full native overlay when installed.
        if (FabricLoader.getInstance().isModLoaded("appleskin")) return;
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
            previewSaturation = Math.min(restoredFood,
                currentSaturation + food.nutrition() * food.saturation() * 2.0F);
        }

        if (showSaturation.value()) {
            drawSaturationOverlay(graphics, right, top, currentSaturation, 0.0F, 1.0F);
            if (showFoodPreview.value() && previewSaturation > currentSaturation) {
                double pulse = 0.62 + 0.38 * Math.sin(System.currentTimeMillis() / 170.0);
                drawSaturationOverlay(graphics, right, top, currentSaturation,
                    previewSaturation - currentSaturation, (float) pulse);
            }
        }

        if (!showFoodPreview.value() || restoredFood <= foodLevel) return;

        double pulse = 0.5 + 0.5 * Math.sin(System.currentTimeMillis() / 170.0);
        int alpha = 0x60 + (int) Math.round(pulse * 0x80);
        int color = COLORS[Math.max(0, Math.min(COLORS.length - 1, highlightColor.value()))];
        for (int index = 0; index < 10; index++) {
            int iconStart = index * 2;
            int alreadyFull = Math.max(0, Math.min(2, foodLevel - iconStart));
            int filledAfterEating = Math.max(0, Math.min(2, restoredFood - iconStart));
            if (filledAfterEating <= alreadyFull) continue;
            drawFoodIconOutline(graphics, right - 9 - index * 8, top, color, alpha);
        }
    }

    /** Same four fractional saturation sprites and bar progression used by AppleSkin. */
    private void drawSaturationOverlay(
        GuiGraphics graphics, int right, int top, float saturationLevel,
        float saturationGained, float alpha
    ) {
        float modifiedSaturation = Math.max(0.0F, Math.min(saturationLevel + saturationGained, 20.0F));
        int start = saturationGained != 0.0F
            ? (int) Math.max(saturationLevel / 2.0F, 0.0F) : 0;
        int end = (int) Math.ceil(modifiedSaturation / 2.0F);

        int color = COLORS[Math.max(0, Math.min(COLORS.length - 1, highlightColor.value()))];
        float red = ((color >> 16) & 0xFF) / 255.0F;
        float green = ((color >> 8) & 0xFF) / 255.0F;
        float blue = (color & 0xFF) / 255.0F;
        RenderSystem.setShaderColor(red, green, blue, alpha);
        try {
            for (int index = start; index < end; index++) {
                float effective = (modifiedSaturation / 2.0F) - index;
                int textureU = 0;
                if (effective >= 1.0F) textureU = 27;
                else if (effective > 0.5F) textureU = 18;
                else if (effective > 0.25F) textureU = 9;

                graphics.blit(APPLESKIN_ICONS, right - 9 - index * 8, top,
                    0, textureU, 0, 9, 9, 256, 256);
            }
        } finally {
            RenderSystem.setShaderColor(1.0F, 1.0F, 1.0F, 1.0F);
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
        return x >= 0 && x < 9 && y >= 0 && y < FOOD_ICON_MASK.length
            && (FOOD_ICON_MASK[y] & (1 << (8 - x))) != 0;
    }

    @Override
    protected void onInitialize() {
        // The AppleSkin-compatible overlay is drawn after the vanilla food bar.
    }
}
