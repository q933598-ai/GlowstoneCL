package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexConsumer;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.renderer.MultiBufferSource;
import net.minecraft.client.renderer.RenderType;
import net.minecraft.world.entity.Entity;
import org.joml.Matrix4f;

/** Small Lunar-style Glowstone identity row above the local player's own nameplate. */
public final class BrandNametagFeature extends ClientModule {
    private static final String LABEL = "Glowstone Client";
    private static BrandNametagFeature instance;

    public BrandNametagFeature() {
        super("brand_nametag", "Glowstone Nameplate",
            "Shows the white Glowstone emblem and Glowstone Client label above your own name in third person.",
            FeatureCategory.VISUAL, true);
        instance = this;
    }

    public static void render(
        Entity entity, PoseStack poseStack, MultiBufferSource buffers, int packedLight
    ) {
        BrandNametagFeature feature = instance;
        if (feature == null || !feature.isEnabled() || entity == null
            || poseStack == null || buffers == null) return;

        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.player == null || entity != minecraft.player
            || minecraft.options.hideGui || minecraft.options.getCameraType().isFirstPerson()) return;

        float iconSize = 8.0F;
        float gap = 2.5F;
        float textWidth = minecraft.font.width(LABEL);
        float totalWidth = iconSize + gap + textWidth;
        float left = -totalWidth / 2.0F;
        float top = -11.0F;

        poseStack.pushPose();
        poseStack.translate(0.0F, entity.getBbHeight() + 0.5F, 0.0F);
        poseStack.mulPose(minecraft.getEntityRenderDispatcher().cameraOrientation());
        poseStack.scale(-0.025F, -0.025F, 0.025F);

        Matrix4f matrix = poseStack.last().pose();
        VertexConsumer icon = buffers.getBuffer(RenderType.debugQuads());
        // A compact blocky crystal cluster, drawn as a crisp white Glowstone emblem.
        addQuad(icon, matrix, left + 2.5F, top, left + 5.5F, top + 2.0F, 255, 255, 255, 255);
        addQuad(icon, matrix, left + 1.0F, top + 2.0F, left + 7.0F, top + 6.0F, 255, 255, 255, 255);
        addQuad(icon, matrix, left + 2.5F, top + 6.0F, left + 5.5F, top + 8.0F, 255, 255, 255, 255);
        addQuad(icon, matrix, left, top + 3.0F, left + 2.0F, top + 5.0F, 245, 248, 255, 230);
        addQuad(icon, matrix, left + 6.0F, top + 3.0F, left + 8.0F, top + 5.0F, 245, 248, 255, 230);

        minecraft.font.drawInBatch(
            LABEL, left + iconSize + gap, top,
            0xFFFFFFFF, true, matrix, buffers,
            Font.DisplayMode.NORMAL, 0, packedLight
        );
        poseStack.popPose();
    }

    private static void addQuad(
        VertexConsumer consumer, Matrix4f matrix,
        float left, float top, float right, float bottom,
        int red, int green, int blue, int alpha
    ) {
        consumer.addVertex(matrix, left, top, 0.0F).setColor(red, green, blue, alpha);
        consumer.addVertex(matrix, left, bottom, 0.0F).setColor(red, green, blue, alpha);
        consumer.addVertex(matrix, right, bottom, 0.0F).setColor(red, green, blue, alpha);
        consumer.addVertex(matrix, right, top, 0.0F).setColor(red, green, blue, alpha);
    }

    @Override
    protected void onInitialize() {
        // PlayerRendererMixin draws the badge in the nameplate's camera-facing coordinate space.
    }
}
