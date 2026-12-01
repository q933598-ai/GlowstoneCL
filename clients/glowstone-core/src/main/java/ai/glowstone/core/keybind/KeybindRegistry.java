package ai.glowstone.core.keybind;

import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.Set;

/**
 * Registry for logical client actions and their user-selected key chords.
 * Conflicts are reported rather than silently overriding another action.
 */
public final class KeybindRegistry {
    private final Map<String, Keybind> keybinds = new LinkedHashMap<String, Keybind>();

    public synchronized void register(Keybind keybind) {
        if (keybind == null) {
            throw new IllegalArgumentException("Keybind must not be null");
        }
        if (keybinds.containsKey(keybind.actionId())) {
            throw new IllegalStateException("Duplicate Glowstone keybind action: " + keybind.actionId());
        }
        keybinds.put(keybind.actionId(), keybind);
    }

    public synchronized Optional<Keybind> find(String actionId) {
        return Optional.ofNullable(keybinds.get(actionId));
    }

    public synchronized void rebind(String actionId, String inputId, Set<KeyModifier> modifiers) {
        if (!keybinds.containsKey(actionId)) {
            throw new IllegalArgumentException("Unknown Glowstone keybind action: " + actionId);
        }
        keybinds.put(actionId, new Keybind(actionId, inputId, modifiers));
    }

    public synchronized List<Keybind> conflictsFor(String actionId) {
        Keybind selected = keybinds.get(actionId);
        if (selected == null || !selected.isBound()) {
            return Collections.emptyList();
        }

        List<Keybind> conflicts = new ArrayList<Keybind>();
        for (Keybind candidate : keybinds.values()) {
            if (!candidate.actionId().equals(actionId) && selected.conflictsWith(candidate)) {
                conflicts.add(candidate);
            }
        }
        return Collections.unmodifiableList(conflicts);
    }

    public synchronized List<String> actionsFor(String inputId, Set<KeyModifier> modifiers) {
        List<String> actions = new ArrayList<String>();
        for (Keybind keybind : keybinds.values()) {
            if (keybind.matches(inputId, modifiers)) {
                actions.add(keybind.actionId());
            }
        }
        return Collections.unmodifiableList(actions);
    }

    public synchronized Collection<Keybind> all() {
        List<Keybind> snapshot = new ArrayList<Keybind>(keybinds.values());
        return Collections.unmodifiableList(snapshot);
    }
}
