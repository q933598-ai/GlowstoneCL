package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.CapeFeature;
import net.minecraft.client.player.AbstractClientPlayer;
import net.minecraft.client.resources.PlayerSkin;
import net.minecraft.resources.ResourceLocation;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/** Supplies the launcher's active cape to Minecraft's normal player-skin renderer. */
@Mixin(AbstractClientPlayer.class)
abstract class AbstractClientPlayerMixin {
    @Inject(method = "getSkin", at = @At("RETURN"), cancellable = true)
    private void glowstone$applyActiveCape(CallbackInfoReturnable<PlayerSkin> callback) {
        AbstractClientPlayer player = (AbstractClientPlayer) (Object) this;
        ResourceLocation cape = CapeFeature.textureFor(player);
        if (cape == null) return;

        PlayerSkin current = callback.getReturnValue();
        callback.setReturnValue(new PlayerSkin(
            current.texture(),
            current.textureUrl(),
            cape,
            current.elytraTexture(),
            current.model(),
            current.secure()
        ));
    }
}
