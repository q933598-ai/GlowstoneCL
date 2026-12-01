package ai.glowstone.core.keybind;

import org.junit.Test;

import java.util.Collections;
import java.util.EnumSet;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

public class KeybindRegistryTest {
    @Test
    public void matchesInputAndExactModifierSet() {
        Keybind bind = new Keybind(
            "module.toggle.hud",
            "key.keyboard.h",
            EnumSet.of(KeyModifier.CTRL, KeyModifier.SHIFT)
        );

        assertTrue(bind.matches(
            "key.keyboard.h",
            EnumSet.of(KeyModifier.SHIFT, KeyModifier.CTRL)
        ));
        assertFalse(bind.matches("key.keyboard.h", Collections.<KeyModifier>emptySet()));
    }

    @Test
    public void registryReportsConflictsAndDispatchesAllMatchingActions() {
        KeybindRegistry registry = new KeybindRegistry();
        Keybind first = new Keybind("module.toggle.hud", "key.keyboard.h", Collections.<KeyModifier>emptySet());
        Keybind second = new Keybind("module.toggle.coordinates", "key.keyboard.h", Collections.<KeyModifier>emptySet());
        registry.register(first);
        registry.register(second);

        assertEquals(1, registry.conflictsFor(first.actionId()).size());
        assertEquals(2, registry.actionsFor("key.keyboard.h", Collections.<KeyModifier>emptySet()).size());
    }

    @Test
    public void unboundActionsDoNotMatchOrConflict() {
        KeybindRegistry registry = new KeybindRegistry();
        registry.register(new Keybind("module.toggle.hud", "", Collections.<KeyModifier>emptySet()));

        assertTrue(registry.actionsFor("key.keyboard.h", Collections.<KeyModifier>emptySet()).isEmpty());
        assertTrue(registry.conflictsFor("module.toggle.hud").isEmpty());
    }
}
