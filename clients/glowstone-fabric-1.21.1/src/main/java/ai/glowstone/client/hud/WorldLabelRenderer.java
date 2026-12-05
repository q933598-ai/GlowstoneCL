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

/** World-space waypoint beacons, ground pins and readable camera-facing labels. */
public final class WorldLabelRenderer {
    private static final double BEAM_HEIGHT = 32.0;
    private static final int PANEL_COLOR = 0xD90C111A;

    private WorldLabelRenderer() {
    }

    /**
     * Draws a compact Lunar-style floating tag: waypoint color marker, name and live distance.
     * Text uses the see-through font pass so the destination stays identifiable behind terrain.
     */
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
        float panelWidth = nameWidth + distanceWidth + gap + 20.0F;
        float left = -panelWidth / 2.0F;
        float right = panelWidth / 2.0F;
        float top = -4.0F;
        float bottom = 14.0F;

        Vec3 camera = context.camera().getPosition();
        matrices.pushPose();
        try {
            matrices.translate(
                worldPosition.x - camera.x,
                worldPosition.y - camera.y,
                worldPosition.z - camera.z
            );
            matrices.mulPose(context.camera().rotation());
            float scale = Math.max(0.020F, Math.min(0.095F, labelScale));
            matrices.scale(-scale, -scale, scale);

            Matrix4f pose = matrices.last().pose();
            VertexConsumer quads = buffers.getBuffer(RenderType.debugQuads());
            addQuad(quads, pose, left, top, right, bottom, 0.0F,
                12, 17, 26, 222);

            int red = (color >> 16) & 0xFF;
            int green = (color >> 8) & 0xFF;
            int blue = color & 0xFF;
            addQuad(quads, pose, left, top, left + 2.5F, bottom, 0.002F,
                red, green, blue, 255);

            // A small diamond pin makes the waypoint color identifiable at a glance.
            float pinX = left + 7.0F;
            float pinY = 5.0F;
            addQuad(quads, pose, pinX - 2.0F, pinY, pinX, pinY - 2.0F, 0.004F,
                red, green, blue, 255);
            addQuad(quads, pose, pinX, pinY - 2.0F, pinX + 2.0F, pinY, 0.004F,
                red, green, blue, 255);
            addQuad(quads, pose, pinX, pinY, pinX + 2.0F, pinY + 2.0F, 0.004F,
                red, green, blue, 255);
            addQuad(quads, pose, pinX - 2.0F, pinY, pinX, pinY + 2.0F, 0.004F,
                red, green, blue, 255);

            VertexConsumer lines = buffers.getBuffer(RenderType.lines());
            LevelRenderer.renderLineBox(
                matrices, lines, new AABB(left, top, -0.003, right, bottom, 0.003),
                red / 255.0F, green / 255.0F, blue / 255.0F, 0.9F
            );

            float textX = left + 13.0F;
            minecraft.font.drawInBatch(
                safeName, textX, 0.0F, 0xFFFFFFFF, true, pose,
                buffers, Font.DisplayMode.SEE_THROUGH, 0, LightTexture.FULL_BRIGHT
            );
            if (distanceWidth > 0) {
                minecraft.font.drawInBatch(
                    distance, textX + nameWidth + gap, 0.0F, 0xFFE7EAF0, true, pose,
                    buffers, Font.DisplayMode.SEE_THROUGH, 0, LightTexture.FULL_BRIGHT
                );
            }
        } finally {
            matrices.popPose();
        }
    }

    private static String fitName(String name, String distance, Minecraft minecraft) {
        int distanceWidth = distance == null || distance.isEmpty()
            ? 0 : minecraft.font.width(distance) + 8;
        int maxNameWidth = Math.max(24, 132 - distanceWidth);
        String result = name;
        while (!result.isEmpty() && minecraft.font.width(result) > maxNameWidth) {
            result = result.substring(0, result.length() - 1);
        }
        return result.length() < name.length() ? result + "…" : result;
    }

    /** Draws a filled, world-oriented quad in the supplied pose. */
    private static void addQuad(
        VertexConsumer consumer, Matrix4f pose,
        float left, float top, float right, float bottom, float z,
        int red, int green, int blue, int alpha
    ) {
        addQuad3d(
            consumer, pose,
            left, top, z, right, top, z,
            right, bottom, z, left, bottom, z,
            red, green, blue, alpha
        );
    }

    private static void addQuad3d(
        VertexConsumer consumer, Matrix4f pose,
        float x1, float y1, float z1,
        float x2, float y2, float z2,
        float x3, float y3, float z3,
        float x4, float y4, float z4,
        int red, int green, int blue, int alpha
    ) {
        consumer.addVertex(pose, x1, y1, z1).setColor(red, green, blue, alpha);
        consumer.addVertex(pose, x2, y2, z2).setColor(red, green, blue, alpha);
        consumer.addVertex(pose, x3, y3, z3).setColor(red, green, blue, alpha);
        consumer.addVertex(pose, x4, y4, z4).setColor(red, green, blue, alpha);
    }

    /** A bright ground pin is always rendered, even when the tall beacon is disabled. */
    public static void drawWaypointMarker(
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

            int red = (color >> 16) & 0xFF;
            int green = (color >> 8) & 0xFF;
            int blue = color & 0xFF;
            VertexConsumer quads = buffers.getBuffer(RenderType.debugQuads());
            // Two layered diamonds sit on the saved block position, like a small beacon crystal.
            addQuad3d(
                quads, matrices.last().pose(),
                -0.42F, 0.10F, 0.0F,
                0.0F, 0.10F, -0.42F,
                0.42F, 0.10F, 0.0F,
                0.0F, 0.10F, 0.42F,
                red, green, blue, 215
            );
            addQuad3d(
                quads, matrices.last().pose(),
                -0.22F, 0.13F, 0.0F,
                0.0F, 0.13F, -0.22F,
                0.22F, 0.13F, 0.0F,
                0.0F, 0.13F, 0.22F,
                255, 255, 255, 240
            );

            VertexConsumer lines = buffers.getBuffer(RenderType.lines());
            LevelRenderer.renderLineBox(
                matrices, lines, new AABB(-0.26, 0.10, -0.26, 0.26, 0.72, 0.26),
                red / 255.0F, green / 255.0F, blue / 255.0F, 1.0F
            );
            LevelRenderer.renderLineBox(
                matrices, lines, new AABB(-0.34, 0.04, -0.34, 0.34, 0.16, 0.34),
                red / 255.0F, green / 255.0F, blue / 255.0F, 0.95F
            );
        } finally {
            matrices.popPose();
        }
    }

    /**
     * Tall translucent four-sided beam with a bright core.
     * This makes the waypoint destination stand out like a beacon while exploring the world.
     */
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

            int red = (color >> 16) & 0xFF;
            int green = (color >> 8) & 0xFF;
            int blue = color & 0xFF;
            float pulse = (float) (0.78 + 0.22 * Math.sin(System.currentTimeMillis() / 360.0));
            VertexConsumer quads = buffers.getBuffer(RenderType.debugQuads());
            Matrix4f pose = matrices.last().pose();

            addVerticalBeam(quads, pose, 0.18F, 0.52F, (float) BEAM_HEIGHT,
                red, green, blue, (int) (38 * pulse));
            addVerticalBeam(quads, pose, 0.055F, 0.52F, (float) BEAM_HEIGHT,
                Math.min(255, red + 35), Math.min(255, green + 35), Math.min(255, blue + 35),
                (int) (112 * pulse));

            VertexConsumer lines = buffers.getBuffer(RenderType.lines());
            LevelRenderer.renderLineBox(
                matrices, lines, new AABB(-0.20, 0.48, -0.20, 0.20, 0.86, 0.20),
                red / 255.0F, green / 255.0F, blue / 255.0F, 1.0F
            );
        } finally {
            matrices.popPose();
        }
    }

    private static void addVerticalBeam(
        VertexConsumer consumer, Matrix4f pose, float radius,
        float bottom, float top,
        int red, int green, int blue, int alpha
    ) {
        float negative = -radius;
        float positive = radius;
        // Front, back, left and right faces of the vertical beam.
        addQuad3d(consumer, pose,
            negative, bottom, negative, positive, bottom, negative,
            positive, top, negative, negative, top, negative,
            red, green, blue, alpha);
        addQuad3d(consumer, pose,
            positive, bottom, positive, negative, bottom, positive,
            negative, top, positive, positive, top, positive,
            red, green, blue, alpha);
        addQuad3d(consumer, pose,
            negative, bottom, positive, negative, bottom, negative,
            negative, top, negative, negative, top, positive,
            red, green, blue, alpha);
        addQuad3d(consumer, pose,
            positive, bottom, negative, positive, bottom, positive,
            positive, top, positive, positive, top, negative,
            red, green, blue, alpha);
    }

    /** Backwards-compatible default-color overload. */
    public static void drawWaypointBeam(WorldRenderContext context, Vec3 worldPosition) {
        drawWaypointBeam(context, worldPosition, 0xFFFFD166);
    }
}
