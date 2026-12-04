package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.ArmorBarStyleFeature;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.entity.player.Player;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Applies a temporary material/enchanted tint to the existing vanilla armor sprites. */
@Mixin(Gui.class)
abstract class ArmorBarMixin {
    @Inject(method = "renderArmor", at = @At("HEAD"))
    private static void glowstone$applyArmorTint(
        GuiGraphics graphics, Player player, int y, int heartRows, int height, int x,
        CallbackInfo callback
    ) {
        int color = ArmorBarStyleFeature.tintFor(player);
        graphics.setColor(
            ((color >> 16) & 0xFF) / 255.0F,
            ((color >> 8) & 0xFF) / 255.0F,
            (color & 0xFF) / 255.0F,
            ((color >>> 24) & 0xFF) / 255.0F
        );
    }

    @Inject(method = "renderArmor", at = @At("TAIL"))
    private static void glowstone$resetArmorTint(
        GuiGraphics graphics, Player player, int y, int heartRows, int height, int x,
        CallbackInfo callback
    ) {
        graphics.setColor(1.0F, 1.0F, 1.0F, 1.0F);
    }
}
