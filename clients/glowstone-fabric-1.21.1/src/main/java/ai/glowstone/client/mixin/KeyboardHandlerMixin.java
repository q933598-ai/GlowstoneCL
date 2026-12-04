package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.ToggleMovementFeature;
import net.minecraft.client.Minecraft;
import net.minecraft.client.KeyboardHandler;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Tracks physical Shift/Ctrl-equivalent movement keys before toggle state is applied. */
@Mixin(KeyboardHandler.class)
public abstract class KeyboardHandlerMixin {
    @Inject(method = "keyPress", at = @At("TAIL"))
    private void glowstone$movementKeyState(
        long window, int key, int scanCode, int action, int modifiers, CallbackInfo callback
    ) {
        ToggleMovementFeature.onKeyboardInput(Minecraft.getInstance(), window, key, scanCode, action);
    }
}
