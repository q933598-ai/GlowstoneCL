package ai.glowstone.core.setting;

/**
 * Converts a setting value to and from a stable text representation.
 * Implementations must reject malformed input instead of silently coercing it.
 */
public interface SettingCodec<T> {
    String encode(T value);

    T decode(String encoded);
}
