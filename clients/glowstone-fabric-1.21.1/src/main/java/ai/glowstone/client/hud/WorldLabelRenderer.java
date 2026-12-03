package ai.glowstone.client.hud;

import com.mojang.blaze3d.vertex.PoseStack;
import net.fabricmc.fabric.api.client.rendering.v1.WorldRenderContext;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.renderer.LightTexture;
import net.minecraft.world.phys.Vec3;

/** Shared camera-facing world-space text renderer. */
public final class WorldLabelRenderer {
    private WorldLabelRenderer() {
    }

    public static void draw(
        WorldRenderContext context, Vec3 worldPosition, String text, int color
    ) {
        if (text == null || text.isEmpty()) return;
        Minecraft minecraft = Minecraft.getInstance();
        draw(context, worldPosition, text, color, minecraft.font.width(text));
    }

    public static void draw(
        WorldRenderContext context, Vec3 worldPosition, String text, int color, int textWidth
    ) {
        PoseStack matrices = context.matrixStack();
        var buffers = context.consumers();
        if (matrices == null || buffers == null || text == null || text.isEmpty()) return;

        Minecraft minecraft = Minecraft.getInstance();
        Vec3 camera = context.camera().getPosition();
        matrices.pushPose();
        try {
            matrices.translate(
                worldPosition.x - camera.x,
                worldPosition.y - camera.y,
                worldPosition.z - camera.z
            );
            matrices.mulPose(context.camera().rotation());
            matrices.scale(-0.025F, -0.025F, 0.025F);

            float left = -textWidth / 2.0F;
            minecraft.font.drawInBatch(
                text, left, 0.0F, color, false, matrices.last().pose(),
                buffers, Font.DisplayMode.SEE_THROUGH, 0x70070B11, LightTexture.FULL_BRIGHT
            );
        } finally {
            matrices.popPose();
        }
    }
}
