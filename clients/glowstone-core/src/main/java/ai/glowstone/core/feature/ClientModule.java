package ai.glowstone.core.feature;

import ai.glowstone.core.setting.Setting;
import ai.glowstone.core.setting.SettingRegistry;

import java.util.Objects;

/**
 * A user-facing, toggleable module in the Glowstone client.
 *
 * A module contains only shared metadata and settings. Game callbacks belong
 * to version/loader adapter subclasses, so the module itself stays portable.
 */
public abstract class ClientModule extends ClientFeature {
    private final String description;
    private final FeatureCategory category;
    private final SettingRegistry settings = new SettingRegistry();

    protected ClientModule(
        String id,
        String displayName,
        String description,
        FeatureCategory category,
        boolean enabledByDefault
    ) {
        super(id, displayName, enabledByDefault);
        this.description = Objects.requireNonNull(description, "description");
        this.category = Objects.requireNonNull(category, "category");
    }

    public final String description() {
        return description;
    }

    public final FeatureCategory category() {
        return category;
    }

    public final SettingRegistry settings() {
        return settings;
    }

    protected final void registerSetting(Setting<?> setting) {
        settings.register(setting);
    }
}
