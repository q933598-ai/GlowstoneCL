package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.PerspectiveHudFeature;
import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.client.renderer.MultiBufferSource;
import net.minecraft.client.renderer.entity.LivingEntityRenderer;
import net.minecraft.world.entity.LivingEntity;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Hooks the actual player-model render pass, which also runs for the local player in F5. */
@Mixin(LivingEntityRenderer.class)
public abstract class LivingEntityRendererMixin {
    @Inject(method = "render", at = @At("TAIL"))
    private void glowstone$renderLocalNameTag(
        LivingEntity entity,
        float entityYaw,
        float partialTick,
        PoseStack matrices,
        MultiBufferSource buffers,
        int packedLight,
        CallbackInfo callback
    ) {
        if (entity instanceof LocalPlayer localPlayer) {
            PerspectiveHudFeature.renderLocalNameTag(localPlayer, matrices, buffers);
        }
    }
}
