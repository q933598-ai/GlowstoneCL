package ai.glowstone.client.mixin;

import ai.glowstone.client.GlowstoneClient;
import net.minecraft.client.gui.components.DebugScreenOverlay;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

import java.util.ArrayList;
import java.util.List;

/** Adds Glowstone's version to the Minecraft line in the left F3 column. */
@Mixin(DebugScreenOverlay.class)
abstract class DebugScreenOverlayMixin {
    @Inject(method = "getGameInformation", at = @At("RETURN"), cancellable = true)
    private void glowstone$appendClientVersion(CallbackInfoReturnable<List<String>> callback) {
        List<String> lines = new ArrayList<String>(callback.getReturnValue());
        for (int index = 0; index < lines.size(); index++) {
            String line = lines.get(index);
            if (line != null && line.contains("Minecraft ")) {
                lines.set(index, line + "  |  Glowstone Client " + GlowstoneClient.VERSION);
                callback.setReturnValue(lines);
                return;
            }
        }
        lines.add(0, "Glowstone Client " + GlowstoneClient.VERSION);
        callback.setReturnValue(lines);
    }
}
