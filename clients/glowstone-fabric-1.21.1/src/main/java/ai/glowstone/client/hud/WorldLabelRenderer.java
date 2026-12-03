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

/** Camera-facing world text and compact, color-coded waypoint markers. */
public final class WorldLabelRenderer {
    private WorldLabelRenderer() {
    }

    public static void draw(
        WorldRenderContext context, Vec3 worldPosition, String text, int color
    ) {
        if (text == null || text.isEmpty()) return;
        Minecraft minecraft = Minecraft.getInstance();
        draw(context, worldPosition, text, color, minecraft.font.width(text), 0.035F);
    }

    public static void draw(
        WorldRenderContext context, Vec3 worldPosition, String text, int color, int textWidth
    ) {
        draw(context, worldPosition, text, color, textWidth, 0.035F);
    }

    public static void draw(
        WorldRenderContext context, Vec3 worldPosition, String text,
        int color, int textWidth, float labelScale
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
            float scale = Math.max(0.035F, Math.min(0.24F, labelScale));
            matrices.scale(-scale, -scale, scale);

            float left = -textWidth / 2.0F;
            minecraft.font.drawInBatch(
                text, left, 0.0F, color, true, matrices.last().pose(),
                buffers, Font.DisplayMode.SEE_THROUGH, 0xB8000000, LightTexture.FULL_BRIGHT
            );
        } finally {
            matrices.popPose();
        }
    }

    /** Draws a compact, waypoint-colored beacon and a distinct marker at ground level. */
    public static void drawWaypointBeam(
        WorldRenderContext context, Vec3 worldPosition, int color
    ) {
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
            float red = ((color >> 16) & 0xFF) / 255.0F;
            float green = ((color >> 8) & 0xFF) / 255.0F;
            float blue = (color & 0xFF) / 255.0F;

            LevelRenderer.renderLineBox(
                matrices, lines,
                new AABB(-0.035, 0.15, -0.035, 0.035, 7.5, 0.035),
                red, green, blue, 0.86F
            );
            LevelRenderer.renderLineBox(
                matrices, lines,
                new AABB(-0.22, 2.10, -0.22, 0.22, 2.52, 0.22),
                red, green, blue, 1.0F
            );
            LevelRenderer.renderLineBox(
                matrices, lines,
                new AABB(-0.18, 0.0, -0.18, 0.18, 0.35, 0.18),
                red, green, blue, 1.0F
            );
        } finally {
            matrices.popPose();
        }
    }

    /** Backwards-compatible default-color overload. */
    public static void drawWaypointBeam(WorldRenderContext context, Vec3 worldPosition) {
        drawWaypointBeam(context, worldPosition, 0xFFFFD166);
    }
}
