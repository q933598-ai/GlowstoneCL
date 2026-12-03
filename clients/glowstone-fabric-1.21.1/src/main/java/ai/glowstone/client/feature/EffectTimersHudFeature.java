package ai.glowstone.client.feature;

import ai.glowstone.client.hud.ArmorHudLayout;
import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.effect.MobEffectInstance;

import java.util.ArrayList;

/** Draws compact countdowns over vanilla status-effect icons; the group is movable. */
public final class EffectTimersHudFeature extends ClientModule {
    private static final ArrayList<TimerEntry> ENTRIES = new ArrayList<TimerEntry>(8);
    private static EffectTimersHudFeature instance;
    private static int cachedPlayerTick = Integer.MIN_VALUE;
    private static int cachedOffsetX = Integer.MIN_VALUE;
    private static int cachedOffsetY = Integer.MIN_VALUE;

    public EffectTimersHudFeature() {
        super("effect_timers", "Potion Effect Timers",
            "Shows the remaining time on vanilla potion icons; timer overlays can be moved in the HUD editor.",
            FeatureCategory.HUD, true);
        instance = this;
    }

    /** Called at the tail of Gui.renderEffects, after vanilla has positioned and drawn the icons. */
    public static void renderEffectTimers(GuiGraphics graphics) {
        EffectTimersHudFeature feature = instance;
        if (feature == null || !feature.isEnabled()) return;

        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.player == null || minecraft.options.hideGui || minecraft.screen != null) return;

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
        // Timers are injected after Minecraft renders the vanilla effect icons.
    }
}
