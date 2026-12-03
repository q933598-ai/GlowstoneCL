package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.effect.MobEffectInstance;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;

/** Draws compact countdowns over vanilla status-effect icons, without creating another HUD panel. */
public final class EffectTimersHudFeature extends ClientModule {
    private static EffectTimersHudFeature instance;

    public EffectTimersHudFeature() {
        super("effect_timers", "Potion Effect Timers",
            "Shows exact remaining time directly over each vanilla potion-effect icon.",
            FeatureCategory.HUD, true);
        instance = this;
    }

    /** Called at the tail of Gui.renderEffects, after vanilla has positioned and drawn the icons. */
    public static void renderEffectTimers(GuiGraphics graphics) {
        EffectTimersHudFeature feature = instance;
        if (feature == null || !feature.isEnabled()) return;

        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.player == null || minecraft.options.hideGui || minecraft.screen != null) return;

        List<MobEffectInstance> effects = new ArrayList<MobEffectInstance>(
            minecraft.player.getActiveEffects());
        effects.sort(Comparator.reverseOrder());

        int beneficialIndex = 0;
        int harmfulIndex = 0;
        int screenWidth = minecraft.getWindow().getGuiScaledWidth();
        int demoOffset = minecraft.isDemo() ? 15 : 0;

        for (MobEffectInstance effect : effects) {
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

            drawTimer(graphics, minecraft, x, y, formatDuration(effect.getDuration()));
        }
    }

    private static void drawTimer(
        GuiGraphics graphics, Minecraft minecraft, int x, int y, String duration
    ) {
        // The small dark strip stays inside the 24x24 vanilla effect icon.
        graphics.fill(x + 1, y + 15, x + 23, y + 23, 0xA0000000);

        float scale = Math.min(0.72F, 20.0F / Math.max(1, minecraft.font.width(duration)));
        graphics.pose().pushPose();
        graphics.pose().translate(x + 12.0F, y + 16.0F, 0.0F);
        graphics.pose().scale(scale, scale, 1.0F);
        graphics.drawCenteredString(minecraft.font, duration, 0, 0, 0xFFFFFFFF);
        graphics.pose().popPose();
    }

    private static String formatDuration(int ticks) {
        if (ticks < 0 || ticks >= 1_000_000) return "∞";

        int totalSeconds = Math.max(0, (ticks + 19) / 20);
        int hours = totalSeconds / 3600;
        int minutes = (totalSeconds % 3600) / 60;
        int seconds = totalSeconds % 60;

        if (hours > 0) {
            return String.format("%d:%02d:%02d", hours, minutes, seconds);
        }
        return String.format("%d:%02d", minutes, seconds);
    }

    @Override
    protected void onInitialize() {
        // Effect timers are injected after Minecraft renders the vanilla effect icons.
    }
}
