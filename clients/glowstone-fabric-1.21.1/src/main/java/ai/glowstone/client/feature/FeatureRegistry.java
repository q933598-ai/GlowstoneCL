package ai.glowstone.client.feature;

import java.util.Collection;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Optional;

/**
 * Stable registration point shared by the client entrypoint and future
 * settings/keybind screens.
 */
public final class FeatureRegistry {
    private final Map<String, ClientFeature> features = new LinkedHashMap<>();

    public void register(ClientFeature feature) {
        if (feature == null) {
            throw new IllegalArgumentException("Feature must not be null");
        }

        ClientFeature previous = features.putIfAbsent(feature.id(), feature);
        if (previous != null) {
            throw new IllegalStateException("Duplicate Glowstone feature id: " + feature.id());
        }

        try {
            feature.initialize();
        } catch (RuntimeException error) {
            features.remove(feature.id(), feature);
            throw error;
        }
    }

    public Optional<ClientFeature> find(String id) {
        return Optional.ofNullable(features.get(id));
    }

    public Collection<ClientFeature> all() {
        return Collections.unmodifiableCollection(features.values());
    }
}
