package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.EnchantmentGlowFeature;
import net.minecraft.client.renderer.ShaderInstance;
import net.minecraft.client.renderer.Uniform;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Tints Minecraft's own enchantment shaders instead of replacing their render layers. */
@Mixin(ShaderInstance.class)
abstract class ShaderInstanceMixin {
    @Inject(method = "apply", at = @At("HEAD"))
    private void glowstone$tintEnchantmentShader(CallbackInfo callback) {
        ShaderInstance shader = (ShaderInstance) (Object) this;
        String name = shader.getName();
        if (name == null || !name.toLowerCase(java.util.Locale.ROOT).contains("glint")) return;

        int color = EnchantmentGlowFeature.colorForShader(name);
        Uniform modulator = shader.COLOR_MODULATOR;
        if (modulator == null) return;

        float red = ((color >> 16) & 0xFF) / 255.0F;
        float green = ((color >> 8) & 0xFF) / 255.0F;
        float blue = (color & 0xFF) / 255.0F;
        modulator.set(red, green, blue, 1.0F);
    }
}
