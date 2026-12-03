package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.AppleSkinHudFeature;
import com.mojang.blaze3d.systems.RenderSystem;
import org.lwjgl.opengl.GL11;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Pseudo;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Coerce;
import org.spongepowered.asm.mixin.injection.Redirect;

/** Optional integration with AppleSkin; it is installed by the Glowstone profile bootstrap. */
@Pseudo
@Mixin(targets = "squeek.appleskin.client.HUDOverlayHandler", remap = false)
public abstract class AppleSkinSaturationColorMixin {
    @Shadow
    private boolean needDisableBlend;

    @Redirect(
        method = "drawSaturationOverlay",
        at = @At(
            value = "INVOKE",
            target = "Lsqueek/appleskin/client/HUDOverlayHandler;enableAlpha(F)V",
            remap = false
        ),
        require = 0,
        remap = false
    )
    private void glowstone$applySaturationTint(@Coerce Object handler, float alpha) {
        needDisableBlend = !GL11.glIsEnabled(GL11.GL_BLEND);
        RenderSystem.enableBlend();

        int color = AppleSkinHudFeature.saturationTint();
        float red = ((color >> 16) & 0xFF) / 255.0F;
        float green = ((color >> 8) & 0xFF) / 255.0F;
        float blue = (color & 0xFF) / 255.0F;
        RenderSystem.setShaderColor(red, green, blue, AppleSkinHudFeature.saturationAlpha(alpha));
        RenderSystem.defaultBlendFunc();
    }
}
