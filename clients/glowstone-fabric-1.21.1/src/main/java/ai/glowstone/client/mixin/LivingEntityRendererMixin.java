package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.PerspectiveHudFeature;
import net.minecraft.client.Minecraft;
import net.minecraft.world.entity.LivingEntity;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
import net.minecraft.client.renderer.entity.LivingEntityRenderer;

/**
 * Lets vanilla render the normal player nameplate for our own avatar in F5.
 *
 * The approach is adapted from Fix85/SelfNametag (MIT); see THIRD_PARTY_NOTICES.md.
 */
@Mixin(LivingEntityRenderer.class)
abstract class LivingEntityRendererMixin {
    @Inject(method = "shouldShowName", at = @At("HEAD"), cancellable = true)
    private void glowstone$showOwnNameplate(
        LivingEntity entity,
        CallbackInfoReturnable<Boolean> callback
    ) {
        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.player == null || entity != minecraft.player) return;
        if (!PerspectiveHudFeature.shouldShowOwnNameplate()) return;
        if (minecraft.options.hideGui || minecraft.options.getCameraType().isFirstPerson()) return;

        // Do not draw the nameplate while the HUD is hidden (F1).
        callback.setReturnValue(true);
    }
}
