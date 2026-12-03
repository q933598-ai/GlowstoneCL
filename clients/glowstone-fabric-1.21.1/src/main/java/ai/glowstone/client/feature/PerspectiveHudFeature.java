package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingCodecs;
import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.client.renderer.LightTexture;
import net.minecraft.client.renderer.MultiBufferSource;
import net.minecraft.client.renderer.entity.EntityRenderDispatcher;
import net.minecraft.client.gui.Font;

/** Draws the local player's own name tag while the F5 camera renders the player model. */
public final class PerspectiveHudFeature extends ClientModule {
    private static PerspectiveHudFeature instance;

    private final Setting<Boolean> showNickname = new Setting<Boolean>(
        "show_nickname", "Show nickname",
        "Displays your own name directly above your player model in third person (F5).",
        true, SettingCodecs.BOOLEAN
    );

    public PerspectiveHudFeature() {
        super("perspective_hud", "Player Name Tag",
            "Renders your nickname above your own model in third person.",
            FeatureCategory.VISUAL, true);
        registerSetting(showNickname);
        instance = this;
    }

    /** Invoked from LivingEntityRenderer after the local player model has rendered. */
    public static void renderLocalNameTag(
        LocalPlayer player, PoseStack matrices, MultiBufferSource buffers
    ) {
        PerspectiveHudFeature feature = instance;
        if (feature == null || !feature.isEnabled() || !feature.showNickname.value()) return;

        Minecraft minecraft = Minecraft.getInstance();
        if (player == null || player != minecraft.player
            || minecraft.options.getCameraType().isFirstPerson()) return;

        EntityRenderDispatcher dispatcher = minecraft.getEntityRenderDispatcher();
        matrices.pushPose();
        try {
            // The renderer's incoming matrix is already translated to this entity's
            // interpolated world position relative to the active camera.
            matrices.translate(0.0D, player.getBbHeight() + 0.45D, 0.0D);
            matrices.mulPose(dispatcher.cameraOrientation());
            matrices.scale(-0.025F, -0.025F, 0.025F);

            String text = "◆ " + player.getName().getString();
            float left = -minecraft.font.width(text) / 2.0F;
            minecraft.font.drawInBatch(
                text,
                left,
                0.0F,
                0xFFFFFFFF,
                false,
                matrices.last().pose(),
                buffers,
                Font.DisplayMode.SEE_THROUGH,
                0x90070B11,
                LightTexture.FULL_BRIGHT
            );
        } finally {
            matrices.popPose();
        }
    }

    @Override
    protected void onInitialize() {
        // The name tag is rendered from LivingEntityRendererMixin, not the HUD layer.
    }
}
