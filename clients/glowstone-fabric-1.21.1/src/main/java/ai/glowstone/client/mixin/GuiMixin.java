package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.AppleSkinHudFeature;
import ai.glowstone.client.feature.EffectTimersHudFeature;
import ai.glowstone.client.feature.WaypointFeature;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.entity.player.Player;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Hooks the two vanilla HUD renderers so add-ons stay attached to their original icons. */
@Mixin(Gui.class)
public abstract class GuiMixin {
    @Inject(method = "renderFood", at = @At("TAIL"))
    private void glowstone$renderFoodOverlay(
        GuiGraphics graphics, Player player, int top, int right, CallbackInfo callback
    ) {
        AppleSkinHudFeature.renderFoodOverlay(graphics, player, top, right);
    }

    @Inject(method = "renderEffects", at = @At("TAIL"))
    private void glowstone$renderEffectTimers(
        GuiGraphics graphics, DeltaTracker tracker, CallbackInfo callback
    ) {
        EffectTimersHudFeature.renderEffectTimers(graphics);
        WaypointFeature.renderHudIndicator(graphics);
    }
}
