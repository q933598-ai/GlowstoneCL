package ai.glowstone.client.hud;

import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexConsumer;
import net.fabricmc.fabric.api.client.rendering.v1.WorldRenderContext;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.renderer.LevelRenderer;
import net.minecraft.client.renderer.LightTexture;
import net.minecraft.client.renderer.RenderType;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;

/** Camera-facing world text and the visible world-space waypoint beacon. */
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
                buffers, Font.DisplayMode.SEE_THROUGH, 0xE0101116, LightTexture.FULL_BRIGHT
            );
        } finally {
            matrices.popPose();
        }
    }

    /** Renders a narrow, tall beacon and a cap at the waypoint's exact position. */
    public static void drawWaypointBeam(WorldRenderContext context, Vec3 worldPosition) {
        PoseStack matrices = context.matrixStack();
        var buffers = context.consumers();
        if (matrices == null || buffers == null) return;

        Vec3 camera = context.camera().getPosition();
        matrices.pushPose();
        try {
            matrices.translate(
                worldPosition.x - camera.x,
                worldPosition.y - camera.y,
                worldPosition.z - camera.z
            );
            VertexConsumer lines = buffers.getBuffer(RenderType.lines());
            // Two close outlines create a brighter beacon core without a texture dependency.
            LevelRenderer.renderLineBox(
                matrices, lines,
                new AABB(-0.13, 0.0, -0.13, 0.13, 24.0, 0.13),
                1.0F, 0.58F, 0.16F, 0.98F
            );
            LevelRenderer.renderLineBox(
                matrices, lines,
                new AABB(-0.22, 23.55, -0.22, 0.22, 24.0, 0.22),
                1.0F, 0.82F, 0.42F, 1.0F
            );
        } finally {
            matrices.popPose();
        }
    }
}
