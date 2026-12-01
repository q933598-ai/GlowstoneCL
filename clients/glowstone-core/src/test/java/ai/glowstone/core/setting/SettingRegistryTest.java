package ai.glowstone.core.setting;

import org.junit.Test;

import java.util.LinkedHashMap;
import java.util.Map;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.fail;

public class SettingRegistryTest {
    @Test
    public void valuesCanBeEncodedAndRestored() {
        Setting<Integer> opacity = new Setting<Integer>(
            "opacity", "Opacity", "", 70, SettingCodecs.INTEGER,
            value -> value >= 0 && value <= 100
        );
        SettingRegistry registry = new SettingRegistry();
        registry.register(opacity);

        opacity.setValue(35);
        Map<String, String> saved = registry.encodeValues();
        opacity.reset();
        registry.loadValues(saved);

        assertEquals(Integer.valueOf(35), opacity.value());
    }

    @Test
    public void invalidLoadDoesNotPartiallyUpdateRegistry() {
        Setting<Integer> opacity = new Setting<Integer>(
            "opacity", "Opacity", "", 70, SettingCodecs.INTEGER,
            value -> value >= 0 && value <= 100
        );
        Setting<Boolean> enabled = new Setting<Boolean>(
            "enabled", "Enabled", "", false, SettingCodecs.BOOLEAN
        );
        SettingRegistry registry = new SettingRegistry();
        registry.register(opacity);
        registry.register(enabled);

        Map<String, String> invalid = new LinkedHashMap<String, String>();
        invalid.put("opacity", "42");
        invalid.put("enabled", "sometimes");

        try {
            registry.loadValues(invalid);
            fail("Expected malformed boolean to be rejected");
        } catch (IllegalArgumentException expected) {
            assertEquals(Integer.valueOf(70), opacity.value());
            assertEquals(Boolean.FALSE, enabled.value());
        }
    }

    @Test
    public void unknownSettingsAreIgnored() {
        Setting<Integer> opacity = new Setting<Integer>(
            "opacity", "Opacity", "", 70, SettingCodecs.INTEGER
        );
        SettingRegistry registry = new SettingRegistry();
        registry.register(opacity);

        Map<String, String> saved = new LinkedHashMap<String, String>();
        saved.put("removed_setting", "123");
        saved.put("opacity", "50");
        registry.loadValues(saved);

        assertEquals(Integer.valueOf(50), opacity.value());
    }
}
