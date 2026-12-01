package ai.glowstone.core.feature;

import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;

/**
 * Version-independent feature registry shared by every Glowstone adapter.
 */
public final class FeatureRegistry {
    private final Map<String, ClientFeature> features = new LinkedHashMap<String, ClientFeature>();

    public synchronized void register(ClientFeature feature) {
        if (feature == null) {
            throw new IllegalArgumentException("Feature must not be null");
        }

        if (features.containsKey(feature.id())) {
            throw new IllegalStateException("Duplicate Glowstone feature id: " + feature.id());
        }

        features.put(feature.id(), feature);
        try {
            feature.initialize();
        } catch (RuntimeException error) {
            features.remove(feature.id());
            throw error;
        }
    }

    public synchronized Optional<ClientFeature> find(String id) {
        return Optional.ofNullable(features.get(id));
    }

    /**
     * Returns an immutable snapshot, not a live view of the mutable registry.
     */
    public synchronized Collection<ClientFeature> all() {
        List<ClientFeature> snapshot = new ArrayList<ClientFeature>(features.values());
        return Collections.unmodifiableList(snapshot);
    }

    /**
     * Returns all user-facing modules in registration order.
     */
    public synchronized List<ClientModule> modules() {
        List<ClientModule> snapshot = new ArrayList<ClientModule>();
        for (ClientFeature feature : features.values()) {
            if (feature instanceof ClientModule) {
                snapshot.add((ClientModule) feature);
            }
        }
        return Collections.unmodifiableList(snapshot);
    }

    public synchronized int size() {
        return features.size();
    }
}
