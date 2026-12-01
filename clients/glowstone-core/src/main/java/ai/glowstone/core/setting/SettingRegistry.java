package ai.glowstone.core.setting;

import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;

/**
 * Ordered registry for a module's typed settings.
 *
 * loadValues() validates every known value before applying any of them, so a
 * malformed configuration cannot leave the registry half-updated.
 */
public final class SettingRegistry {
    private final Map<String, Setting<?>> settings = new LinkedHashMap<String, Setting<?>>();

    public synchronized void register(Setting<?> setting) {
        if (setting == null) {
            throw new IllegalArgumentException("Setting must not be null");
        }
        if (settings.containsKey(setting.id())) {
            throw new IllegalStateException("Duplicate Glowstone setting id: " + setting.id());
        }
        settings.put(setting.id(), setting);
    }

    public synchronized Optional<Setting<?>> find(String id) {
        return Optional.ofNullable(settings.get(id));
    }

    public synchronized Collection<Setting<?>> all() {
        List<Setting<?>> snapshot = new ArrayList<Setting<?>>(settings.values());
        return Collections.unmodifiableList(snapshot);
    }

    public synchronized Map<String, String> encodeValues() {
        Map<String, String> encoded = new LinkedHashMap<String, String>();
        for (Setting<?> setting : settings.values()) {
            encoded.put(setting.id(), encode(setting));
        }
        return Collections.unmodifiableMap(encoded);
    }

    public synchronized void loadValues(Map<String, String> encodedValues) {
        if (encodedValues == null) {
            throw new IllegalArgumentException("Encoded settings must not be null");
        }

        List<Runnable> pendingChanges = new ArrayList<Runnable>();
        for (Map.Entry<String, String> entry : encodedValues.entrySet()) {
            Setting<?> setting = settings.get(entry.getKey());
            if (setting != null) {
                pendingChanges.add(prepareChange(setting, entry.getValue()));
            }
            // Unknown settings are ignored for forward/backward compatibility.
        }

        for (Runnable pendingChange : pendingChanges) {
            pendingChange.run();
        }
    }

    private static String encode(Setting<?> setting) {
        return setting.encodeValue();
    }

    private static <T> Runnable prepareChange(Setting<T> setting, String encoded) {
        final T decoded = setting.decodeValue(encoded);
        return new Runnable() {
            @Override
            public void run() {
                setting.setValue(decoded);
            }
        };
    }
}
