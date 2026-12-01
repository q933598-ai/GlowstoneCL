package ai.glowstone.core.feature;

import java.util.Objects;

/**
 * Platform-independent base class for a user-toggleable Glowstone feature.
 *
 * Implementations may live in a game adapter and register their callbacks in
 * onInitialize(). The enabled flag is checked by those callbacks, so toggling
 * a feature does not require registering or unregistering global listeners.
 *
 * This class deliberately uses only Java 8 APIs and has no Minecraft/loader
 * dependency, so the same core library can be shared by older game versions.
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

    public final synchronized boolean isInitialized() {
        return initialized;
    }

    public final synchronized void initialize() {
        if (initialized) {
            throw new IllegalStateException("Feature already initialized: " + id);
        }
        initialized = true;
        onInitialize();
    }

    /**
     * Adapter-side hook for registering this feature with the current game API.
     * Keep common state and feature logic in the core whenever possible.
     */
    protected abstract void onInitialize();

    private static String requireText(String value, String field) {
        Objects.requireNonNull(value, field);
        if (value.trim().isEmpty()) {
            throw new IllegalArgumentException(field + " must not be blank");
        }
        return value;
    }
}
