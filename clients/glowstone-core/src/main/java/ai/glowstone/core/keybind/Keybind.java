package ai.glowstone.core.keybind;

import java.util.Collections;
import java.util.EnumSet;
import java.util.Objects;
import java.util.Set;

/**
 * A logical action binding. inputId uses a stable adapter-facing identifier,
 * such as "key.keyboard.r" or "key.mouse.left"; this module does not interpret
 * platform key codes.
 */
public final class Keybind {
    private final String actionId;
    private final String inputId;
    private final Set<KeyModifier> modifiers;

    public Keybind(String actionId, String inputId, Set<KeyModifier> modifiers) {
        this.actionId = requireText(actionId, "actionId");
        this.inputId = inputId == null ? "" : inputId.trim();
        EnumSet<KeyModifier> copy = modifiers == null || modifiers.isEmpty()
            ? EnumSet.noneOf(KeyModifier.class)
            : EnumSet.copyOf(modifiers);
        this.modifiers = Collections.unmodifiableSet(copy);
    }

    public String actionId() {
        return actionId;
    }

    public String inputId() {
        return inputId;
    }

    public Set<KeyModifier> modifiers() {
        return modifiers;
    }

    public boolean isBound() {
        return !inputId.isEmpty();
    }

    public boolean matches(String input, Set<KeyModifier> activeModifiers) {
        if (!isBound() || input == null || !inputId.equals(input)) {
            return false;
        }
        Set<KeyModifier> normalized = activeModifiers == null || activeModifiers.isEmpty()
            ? Collections.<KeyModifier>emptySet()
            : activeModifiers;
        return modifiers.equals(normalized);
    }

    public boolean conflictsWith(Keybind other) {
        return other != null
            && isBound()
            && other.isBound()
            && inputId.equals(other.inputId)
            && modifiers.equals(other.modifiers);
    }

    private static String requireText(String value, String field) {
        Objects.requireNonNull(value, field);
        if (value.trim().isEmpty()) {
            throw new IllegalArgumentException(field + " must not be blank");
        }
        return value;
    }
}
