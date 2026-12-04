package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.BrandNametagFeature;
import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.renderer.MultiBufferSource;
import net.minecraft.client.renderer.entity.EntityRenderer;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.Entity;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Adds Glowstone's client badge in the same billboard space as the vanilla player name. */
@Mixin(EntityRenderer.class)
abstract class EntityRendererMixin {
    @Inject(method = "renderNameTag", at = @At("HEAD"))
    private void glowstone$renderBrandBadge(
        Entity entity, Component displayName, PoseStack poseStack,
        MultiBufferSource buffers, int packedLight, float partialTick,
        CallbackInfo callback
    ) {
        BrandNametagFeature.render(entity, poseStack, buffers, packedLight);
    }
}
