package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.Minecraft;
import net.minecraft.world.effect.MobEffectInstance;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;

/** Adds readable duration labels beside Minecraft's usual status-effect area. */
public final class EffectTimersHudFeature extends ClientModule {
    private final Setting<Boolean> showAmplifier = new Setting<Boolean>(
        "show_amplifier", "Show level", "Shows the amplifier level next to each effect name.",
        true, SettingCodecs.BOOLEAN
    );

    public EffectTimersHudFeature() {
        super("effect_timers", "Potion Effect Timers",
            "Shows the remaining duration for every active potion effect.",
            FeatureCategory.HUD, true);
        registerSetting(showAmplifier);
    }

    @Override
    protected void onInitialize() {
        HudRenderCallback.EVENT.register((graphics, tickCounter) -> {
            if (!isEnabled()) return;
            Minecraft minecraft = Minecraft.getInstance();
            if (minecraft.player == null || minecraft.options.hideGui) return;

            List<MobEffectInstance> effects = new ArrayList<MobEffectInstance>(minecraft.player.getActiveEffects());
            effects.sort(Comparator.comparingInt(MobEffectInstance::getDuration));

            int panelWidth = 156;
            int x = minecraft.getWindow().getGuiScaledWidth() - panelWidth - 8;
            int y = 8;
            int rendered = 0;
            for (MobEffectInstance effect : effects) {
                if (rendered >= 8) break;

                String name = effect.getEffect().value().getDisplayName().getString();
                if (showAmplifier.value()) name += " " + romanLevel(effect.getAmplifier() + 1);
                String duration = formatDuration(effect.getDuration());

                int rowY = y + rendered * 21;
                graphics.fill(x, rowY, x + panelWidth, rowY + 19, 0xA90B1018);
                graphics.fill(x, rowY, x + 3, rowY + 19,
                    0xFF000000 | effect.getEffect().value().getColor());
                String fittedName = fit(name, minecraft, panelWidth - 60);
                graphics.drawString(minecraft.font, fittedName, x + 8, rowY + 5, 0xFFF0F3F7, true);
                graphics.drawString(minecraft.font, duration,
                    x + panelWidth - minecraft.font.width(duration) - 7, rowY + 5, 0xFFFFD89A, true);
                rendered++;
            }
        });
    }

    private static String formatDuration(int ticks) {
        if (ticks < 0 || ticks >= 1_000_000) return "∞";
        int total = Math.max(0, (ticks + 19) / 20);
        int hours = total / 3600;
        int minutes = (total % 3600) / 60;
        int seconds = total % 60;
        return hours > 0
            ? String.format("%d:%02d:%02d", hours, minutes, seconds)
            : String.format("%d:%02d", minutes, seconds);
    }

    private static String romanLevel(int level) {
        switch (level) {
            case 1: return "I";
            case 2: return "II";
            case 3: return "III";
            case 4: return "IV";
            case 5: return "V";
            default: return Integer.toString(level);
        }
    }

    private static String fit(String value, Minecraft minecraft, int maxWidth) {
        String result = value;
        while (!result.isEmpty() && minecraft.font.width(result) > maxWidth) {
            result = result.substring(0, result.length() - 1);
        }
        return result.length() < value.length() ? result + "…" : result;
    }
}
