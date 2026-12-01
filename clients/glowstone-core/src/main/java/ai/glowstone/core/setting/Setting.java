package ai.glowstone.core.setting;

import java.util.Objects;
import java.util.function.Predicate;

/**
 * A typed setting whose definition and current value are independent of any
 * Minecraft version, loader, UI toolkit or persistence implementation.
 */
public final class Setting<T> {
    private final String id;
    private final String displayName;
    private final String description;
    private final T defaultValue;
    private final SettingCodec<T> codec;
    private final Predicate<T> validator;
    private volatile T value;

    public Setting(
        String id,
        String displayName,
        String description,
        T defaultValue,
        SettingCodec<T> codec
    ) {
        this(id, displayName, description, defaultValue, codec, value -> true);
    }

    public Setting(
        String id,
        String displayName,
        String description,
        T defaultValue,
        SettingCodec<T> codec,
        Predicate<T> validator
    ) {
        this.id = requireText(id, "id");
        this.displayName = requireText(displayName, "displayName");
        this.description = Objects.requireNonNull(description, "description");
        this.codec = Objects.requireNonNull(codec, "codec");
        this.validator = Objects.requireNonNull(validator, "validator");
        this.defaultValue = validate(defaultValue);
        this.value = this.defaultValue;
    }

    public String id() {
        return id;
    }

    public String displayName() {
        return displayName;
    }

    public String description() {
        return description;
    }

    public T defaultValue() {
        return defaultValue;
    }

    public T value() {
        return value;
    }

    public void setValue(T value) {
        this.value = validate(value);
    }

    public void reset() {
        value = defaultValue;
    }

    public String encodeValue() {
        return codec.encode(value);
    }

    public T decodeValue(String encoded) {
        return validate(codec.decode(Objects.requireNonNull(encoded, "encoded")));
    }

    private T validate(T candidate) {
        Objects.requireNonNull(candidate, "setting value");
        if (!validator.test(candidate)) {
            throw new IllegalArgumentException("Value is outside the allowed range for setting: " + id);
        }
        return candidate;
    }

    private static String requireText(String value, String field) {
        Objects.requireNonNull(value, field);
        if (value.trim().isEmpty()) {
            throw new IllegalArgumentException(field + " must not be blank");
        }
        return value;
    }
}
