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
import org.joml.Matrix4f;

/** Camera-facing world text, waypoint billboards and compact color-coded markers. */
public final class WorldLabelRenderer {
    private WorldLabelRenderer() {
    }

    public static void drawWaypointBillboard(
        WorldRenderContext context,
        Vec3 worldPosition,
        String name,
        String distance,
        int color,
        float labelScale
    ) {
        PoseStack matrices = context.matrixStack();
        var buffers = context.consumers();
        if (matrices == null || buffers == null || name == null || name.isEmpty()) return;

        Minecraft minecraft = Minecraft.getInstance();
        String safeName = fitName(name, distance, minecraft);
        int nameWidth = minecraft.font.width(safeName);
        int distanceWidth = distance == null || distance.isEmpty() ? 0 : minecraft.font.width(distance);
        int gap = distanceWidth > 0 ? 8 : 0;
        float panelWidth = nameWidth + distanceWidth + gap + 14.0F;
        float left = -panelWidth / 2.0F;
        float right = panelWidth / 2.0F;
        float top = -3.0F;
        float bottom = 13.0F;

        Vec3 camera = context.camera().getPosition();
        matrices.pushPose();
        try {
            matrices.translate(
                worldPosition.x - camera.x,
                worldPosition.y - camera.y,
                worldPosition.z - camera.z
            );
            matrices.mulPose(context.camera().rotation());
            float scale = Math.max(0.018F, Math.min(0.085F, labelScale));
            matrices.scale(-scale, -scale, scale);

            Matrix4f pose = matrices.last().pose();
            VertexConsumer quads = buffers.getBuffer(RenderType.debugQuads());
            addQuad(quads, pose, left, top, right, bottom, 0.0F, 13, 19, 28, 205);

            int red = (color >> 16) & 0xFF;
            int green = (color >> 8) & 0xFF;
            int blue = color & 0xFF;
            addQuad(quads, pose, left, top, left + 2.0F, bottom, 0.001F,
                red, green, blue, 255);

            VertexConsumer lines = buffers.getBuffer(RenderType.lines());
            LevelRenderer.renderLineBox(
                matrices, lines, new AABB(left, top, -0.002, right, bottom, 0.002),
                red / 255.0F, green / 255.0F, blue / 255.0F, 0.88F
            );

            float textX = left + 7.0F;
            minecraft.font.drawInBatch(
                safeName, textX, 0.0F, 0xFFF3F5F8, true, pose,
                buffers, Font.DisplayMode.SEE_THROUGH, 0, LightTexture.FULL_BRIGHT
            );
            if (distanceWidth > 0) {
                minecraft.font.drawInBatch(
                    distance, textX + nameWidth + gap, 0.0F, 0xFFD8DEE8, true, pose,
                    buffers, Font.DisplayMode.SEE_THROUGH, 0, LightTexture.FULL_BRIGHT
                );
            }
        } finally {
            matrices.popPose();
        }
    }

    private static String fitName(String name, String distance, Minecraft minecraft) {
        int distanceWidth = distance == null || distance.isEmpty() ? 0 : minecraft.font.width(distance) + 8;
        int maxNameWidth = Math.max(24, 132 - distanceWidth);
        String result = name;
        while (!result.isEmpty() && minecraft.font.width(result) > maxNameWidth) {
            result = result.substring(0, result.length() - 1);
        }
        return result.length() < name.length() ? result + "…" : result;
    }

    private static void addQuad(
        VertexConsumer consumer, Matrix4f pose,
        float left, float top, float right, float bottom, float z,
        int red, int green, int blue, int alpha
    ) {
        consumer.addVertex(pose, left, top, z).setColor(red, green, blue, alpha);
        consumer.addVertex(pose, right, top, z).setColor(red, green, blue, alpha);
        consumer.addVertex(pose, right, bottom, z).setColor(red, green, blue, alpha);
        consumer.addVertex(pose, left, bottom, z).setColor(red, green, blue, alpha);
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
