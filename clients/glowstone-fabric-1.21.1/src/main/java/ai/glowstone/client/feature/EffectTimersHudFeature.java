package ai.glowstone.client.feature;

import ai.glowstone.client.hud.ArmorHudLayout;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.renderer.texture.TextureAtlasSprite;
import net.minecraft.world.effect.MobEffectInstance;

import java.util.ArrayList;
import java.util.List;

/** Movable potion timers with vanilla icons and a compact Lunar-style inventory list. */
public final class EffectTimersHudFeature extends ClientModule {
    private static final ArrayList<TimerEntry> ENTRIES = new ArrayList<TimerEntry>(8);
    private static final String LUNAR_WIDGET_ID = "effect_timers_lunar";
    private static final int LUNAR_WIDTH = 164;
    private static final int LUNAR_ROW_HEIGHT = 20;
    private static EffectTimersHudFeature instance;
    private static int cachedPlayerTick = Integer.MIN_VALUE;
    private static int cachedOffsetX = Integer.MIN_VALUE;
    private static int cachedOffsetY = Integer.MIN_VALUE;

    private final Setting<Integer> hudMode = new Setting<Integer>(
        "hud_mode", "HUD layout",
        "Classic keeps timers under vanilla icons; Lunar moves the real icons into a compact list on the left.",
        0, SettingCodecs.INTEGER, value -> value >= 0 && value <= 1
    );

    public EffectTimersHudFeature() {
        super("effect_timers", "Potion Effect Timers",
            "Shows effect times beside vanilla potion icons or in a draggable compact Lunar-style list.",
            FeatureCategory.HUD, true);
        registerSetting(hudMode);
        instance = this;
    }

    public static boolean isHorizontal() {
        return instance != null && instance.hudMode.value() == 1;
    }

    public static boolean shouldReplaceVanilla() {
        return instance != null && instance.isEnabled() && isHorizontal();
    }

    public static int modeCount() {
        return 2;
    }

    public static String modeName(int mode) {
        return mode == 1 ? "Lunar" : "Classic";
    }

    /** Called at the head of Gui.renderEffects when Lunar mode replaces the vanilla effect list. */
    public static void renderEffectTimers(GuiGraphics graphics) {
        EffectTimersHudFeature feature = instance;
        if (feature == null || !feature.isEnabled()) return;

        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.player == null || minecraft.options.hideGui || minecraft.screen != null) return;

        if (feature.hudMode.value() == 1) {
            renderHorizontal(graphics, minecraft);
            return;
        }

        int sw = minecraft.getWindow().getGuiScaledWidth();
        int sh = minecraft.getWindow().getGuiScaledHeight();
        ArmorHudLayout.syncViewport(sw, sh);
        int anchorX = ArmorHudLayout.x("effect_timers", sw - 25, sw, 25);
        int anchorY = ArmorHudLayout.y("effect_timers", 1, sh, 25);
        int offsetX = anchorX - (sw - 25);
        int offsetY = anchorY - 1;

        int playerTick = minecraft.player.tickCount;
        if (cachedPlayerTick != playerTick || cachedOffsetX != offsetX || cachedOffsetY != offsetY) {
            refreshEntries(minecraft, offsetX, offsetY);
            cachedPlayerTick = playerTick;
            cachedOffsetX = offsetX;
            cachedOffsetY = offsetY;
        }

        for (int i = 0; i < ENTRIES.size(); i++) {
            ENTRIES.get(i).draw(graphics, minecraft);
        }
    }

    private static void renderHorizontal(GuiGraphics graphics, Minecraft minecraft) {
        List<MobEffectInstance> effects = new ArrayList<MobEffectInstance>();
        for (MobEffectInstance effect : minecraft.player.getActiveEffects()) {
            if (effect.showIcon()) effects.add(effect);
        }
        if (effects.isEmpty()) return;

        int sw = minecraft.getWindow().getGuiScaledWidth();
        int sh = minecraft.getWindow().getGuiScaledHeight();
        ArmorHudLayout.syncViewport(sw, sh);
        int widgetWidth = Math.min(LUNAR_WIDTH, Math.max(1, sw - 8));
        int widgetHeight = effects.size() * LUNAR_ROW_HEIGHT;
        int defaultY = Math.max(0, sh / 2 - widgetHeight / 2);
        int x = ArmorHudLayout.x(LUNAR_WIDGET_ID, 8, sw, widgetWidth);
        int y = ArmorHudLayout.y(LUNAR_WIDGET_ID, defaultY, sh, widgetHeight);

        for (int index = 0; index < effects.size(); index++) {
            MobEffectInstance effect = effects.get(index);
            int rowY = y + index * LUNAR_ROW_HEIGHT;
            TextureAtlasSprite icon = minecraft.getMobEffectTextures().get(effect.getEffect());
            String name = effect.getEffect().value().getDisplayName().getString();
            if (effect.getAmplifier() > 0) {
                name += " " + romanLevel(effect.getAmplifier() + 1);
            }
            String duration = formatDurationBucket(durationBucket(effect.getDuration()));
            String text = fitText(name + "  " + duration, minecraft, widgetWidth - 24);

            graphics.fill(x, rowY, x + widgetWidth, rowY + LUNAR_ROW_HEIGHT - 1, 0x65000000);
            graphics.blit(x + 1, rowY + 1, 0, 18, 18, icon);
            graphics.drawString(minecraft.font, text, x + 23, rowY + 6, 0xFFE7E9ED, false);
        }
    }

    private static String fitText(String value, Minecraft minecraft, int maxWidth) {
        String result = value;
        while (!result.isEmpty() && minecraft.font.width(result) > maxWidth) {
            result = result.substring(0, result.length() - 1);
        }
        return result.length() < value.length() ? result + "…" : result;
    }

    private static String romanLevel(int value) {
        String[] numerals = {"", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"};
        return value >= 1 && value < numerals.length ? numerals[value] : Integer.toString(value);
    }

    private static void refreshEntries(Minecraft minecraft, int offsetX, int offsetY) {
        int entryIndex = 0;
        int beneficialIndex = 0;
        int harmfulIndex = 0;
        int screenWidth = minecraft.getWindow().getGuiScaledWidth();
        int demoOffset = minecraft.isDemo() ? 15 : 0;

        for (MobEffectInstance effect : minecraft.player.getActiveEffects()) {
            if (!effect.showIcon()) continue;

            int x;
            int y;
            if (effect.getEffect().value().isBeneficial()) {
                beneficialIndex++;
                x = screenWidth - 25 * beneficialIndex;
                y = 1 + demoOffset;
            } else {
                harmfulIndex++;
                x = screenWidth - 25 * harmfulIndex;
                y = 27 + demoOffset;
            }

            int seconds = durationBucket(effect.getDuration());
            if (entryIndex < ENTRIES.size()) {
                ENTRIES.get(entryIndex).update(x + offsetX, y + offsetY, seconds, minecraft);
            } else {
                ENTRIES.add(new TimerEntry(x + offsetX, y + offsetY, seconds, minecraft));
            }
            entryIndex++;
        }

        while (ENTRIES.size() > entryIndex) ENTRIES.remove(ENTRIES.size() - 1);
    }

    private static int durationBucket(int ticks) {
        return ticks < 0 ? -1 : Math.max(0, (ticks + 19) / 20);
    }

    private static String formatDurationBucket(int seconds) {
        if (seconds < 0) return "∞";
        int hours = seconds / 3600;
        int minutes = (seconds % 3600) / 60;
        int remainder = seconds % 60;
        if (hours > 0) return hours + ":" + twoDigits(minutes) + ":" + twoDigits(remainder);
        return minutes + ":" + twoDigits(remainder);
    }

    private static String twoDigits(int value) {
        return value < 10 ? "0" + value : Integer.toString(value);
    }

    private static final class TimerEntry {
        private int x;
        private int y;
        private int seconds;
        private String duration;
        private float scale;

        private TimerEntry(int x, int y, int seconds, Minecraft minecraft) {
            update(x, y, seconds, minecraft);
        }

        private void update(int nextX, int nextY, int nextSeconds, Minecraft minecraft) {
            x = nextX;
            y = nextY;
            if (duration == null || seconds != nextSeconds) {
                seconds = nextSeconds;
                duration = formatDurationBucket(nextSeconds);
                scale = Math.min(0.72F, 20.0F / Math.max(1, minecraft.font.width(duration)));
            }
        }

        private void draw(GuiGraphics graphics, Minecraft minecraft) {
            graphics.fill(x + 1, y + 15, x + 23, y + 23, 0xB0000000);
            graphics.pose().pushPose();
            graphics.pose().translate(x + 12.0F, y + 16.0F, 0.0F);
            graphics.pose().scale(scale, scale, 1.0F);
            graphics.drawCenteredString(minecraft.font, duration, 0, 0, 0xFFFFFFFF);
            graphics.pose().popPose();
        }
    }

    @Override
    protected void onInitialize() {
        // Effect overlays are rendered with vanilla's original icon textures.
    }
}
