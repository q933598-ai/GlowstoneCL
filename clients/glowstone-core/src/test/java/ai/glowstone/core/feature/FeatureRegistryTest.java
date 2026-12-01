package ai.glowstone.core.feature;

import org.junit.Test;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;
import static org.junit.Assert.fail;

public class FeatureRegistryTest {
    @Test
    public void registersAndInitializesFeatureOnce() {
        final int[] initialized = {0};
        ClientFeature feature = new ClientFeature("test", "Test", true) {
            @Override
            protected void onInitialize() {
                initialized[0]++;
            }
        };

        FeatureRegistry registry = new FeatureRegistry();
        registry.register(feature);

        assertEquals(1, initialized[0]);
        assertTrue(feature.isInitialized());
        assertEquals(1, registry.size());
    }

    @Test
    public void failedInitializationRemovesFeatureFromRegistry() {
        FeatureRegistry registry = new FeatureRegistry();
        ClientFeature feature = new ClientFeature("broken", "Broken", true) {
            @Override
            protected void onInitialize() {
                throw new IllegalStateException("test failure");
            }
        };

        try {
            registry.register(feature);
            fail("Expected initialization failure");
        } catch (IllegalStateException expected) {
            assertEquals(0, registry.size());
        }
    }
}
