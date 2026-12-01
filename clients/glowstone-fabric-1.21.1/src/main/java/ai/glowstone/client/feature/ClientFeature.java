package ai.glowstone.client.feature;

import java.util.Objects;

/**
 * Base class for a user-toggleable Glowstone client feature.
 *
 * Feature implementations register their game callbacks in onInitialize().
 * The enabled flag is checked by the callback, so toggling a feature does not
 * require registering or unregistering global event listeners.
 */
public abstract class ClientFeature {
    private final String id;
    private final String displayName;
    private volatile boolean enabled;
    private boolean initialized;

    protected ClientFeature(String id, String displayName, boolean enabledByDefault) {
        this.id = requireText(id, "id");
        this.displayName = requireText(displayName, "displayName");
        this.enabled = enabledByDefault;
    }

    public final String id() {
        return id;
    }

    public final String displayName() {
        return displayName;
    }

    public final boolean isEnabled() {
        return enabled;
    }

    public final void setEnabled(boolean enabled) {
        this.enabled = enabled;
    }

    public final void initialize() {
        if (initialized) {
            throw new IllegalStateException("Feature already initialized: " + id);
        }
        initialized = true;
        onInitialize();
    }

    protected abstract void onInitialize();

    private static String requireText(String value, String field) {
        Objects.requireNonNull(value, field);
        if (value.isBlank()) {
            throw new IllegalArgumentException(field + " must not be blank");
        }
        return value;
    }
}
