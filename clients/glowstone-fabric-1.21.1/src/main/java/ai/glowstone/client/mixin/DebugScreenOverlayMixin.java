package ai.glowstone.client.mixin;

import ai.glowstone.client.GlowstoneClient;
import net.minecraft.client.gui.components.DebugScreenOverlay;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

import java.util.ArrayList;
import java.util.List;

/**
 * Adds the client distribution to the left-hand F3 debug information.
 */
@Mixin(DebugScreenOverlay.class)
public abstract class DebugScreenOverlayMixin {
    @Inject(method = "getGameInformation", at = @At("RETURN"))
    private void glowstone$appendClientName(CallbackInfoReturnable<List<String>> callback) {
        List<String> original = callback.getReturnValue();
        if (original == null) {
            return;
        }

        List<String> lines = new ArrayList<String>(original);
        lines.add(1, "Glowstone Client " + GlowstoneClient.VERSION);
        callback.setReturnValue(lines);
    }
}
