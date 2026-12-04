package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.AppleSkinHudFeature;
import ai.glowstone.client.feature.EffectTimersHudFeature;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.entity.player.Player;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Integrates Glowstone's AppleSkin food overlay and alternate potion HUD. */
@Mixin(Gui.class)
public abstract class GuiMixin {
    @Inject(method = "renderFood", at = @At("TAIL"))
    private void glowstone$renderFoodOverlay(
        GuiGraphics graphics, Player player, int top, int right, CallbackInfo callback
    ) {
        AppleSkinHudFeature.renderFoodOverlay(graphics, player, top, right);
    }

    @Inject(method = "renderEffects", at = @At("HEAD"), cancellable = true)
    private void glowstone$replaceVanillaEffects(
        GuiGraphics graphics, DeltaTracker tracker, CallbackInfo callback
    ) {
        Minecraft minecraft = Minecraft.getInstance();
        if (EffectTimersHudFeature.shouldReplaceVanilla()
            && minecraft.player != null && !minecraft.options.hideGui && minecraft.screen == null) {
            EffectTimersHudFeature.renderEffectTimers(graphics);
            callback.cancel();
        }
    }

    @Inject(method = "renderEffects", at = @At("TAIL"))
    private void glowstone$renderClassicEffectTimers(
        GuiGraphics graphics, DeltaTracker tracker, CallbackInfo callback
    ) {
        if (!EffectTimersHudFeature.isHorizontal()) {
            EffectTimersHudFeature.renderEffectTimers(graphics);
        }
    }
}
