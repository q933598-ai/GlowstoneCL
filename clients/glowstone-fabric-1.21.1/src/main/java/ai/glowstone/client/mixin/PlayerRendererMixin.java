package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.BrandNametagFeature;
import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.player.AbstractClientPlayer;
import net.minecraft.client.renderer.MultiBufferSource;
import net.minecraft.client.renderer.entity.player.PlayerRenderer;
import net.minecraft.network.chat.Component;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Adds Glowstone's client badge in the actual player-renderer nameplate path. */
@Mixin(PlayerRenderer.class)
abstract class PlayerRendererMixin {
    @Inject(method = "renderNameTag", at = @At("HEAD"))
    private void glowstone$renderBrandBadge(
        AbstractClientPlayer entity, Component displayName, PoseStack poseStack,
        MultiBufferSource buffers, int packedLight, float partialTick,
        CallbackInfo callback
    ) {
        BrandNametagFeature.render(entity, poseStack, buffers, packedLight);
    }
}
