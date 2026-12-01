package ai.glowstone.client;

import ai.glowstone.client.feature.BrandHudFeature;
import ai.glowstone.client.feature.FeatureRegistry;
import net.fabricmc.api.ClientModInitializer;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class GlowstoneClient implements ClientModInitializer {
    public static final String VERSION = "0.1.0";

    private static final Logger LOGGER = LoggerFactory.getLogger("Glowstone");
    private static final FeatureRegistry FEATURES = new FeatureRegistry();

    @Override
    public void onInitializeClient() {
        FEATURES.register(new BrandHudFeature());

        LOGGER.info(
            "Glowstone Client {} initialized with {} feature(s).",
            VERSION,
            FEATURES.all().size()
        );
    }

    public static FeatureRegistry features() {
        return FEATURES;
    }
}
