package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.CpsHudFeature;
import ai.glowstone.client.feature.KeystrokesHudFeature;
import net.minecraft.client.Minecraft;
import net.minecraft.client.MouseHandler;
import org.lwjgl.glfw.GLFW;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Captures actual mouse presses without counting clicks in menus or screens. */
@Mixin(MouseHandler.class)
abstract class MouseHandlerMixin {
    @Inject(method = "onPress", at = @At("HEAD"))
    private void glowstone$countMousePress(
        long window,
        int button,
        int action,
        int modifiers,
        CallbackInfo callback
    ) {
        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.getWindow().getWindow() != window) return;
        KeystrokesHudFeature.setMouseButton(button, action == GLFW.GLFW_PRESS);
        if (action != GLFW.GLFW_PRESS) return;
        if (minecraft.player == null || minecraft.screen != null) return;
        CpsHudFeature.registerClick(button);
    }
}
