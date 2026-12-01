package ai.glowstone.core.setting;

/**
 * Built-in codecs for values commonly used by client settings.
 */
public final class SettingCodecs {
    public static final SettingCodec<String> STRING = new SettingCodec<String>() {
        @Override
        public String encode(String value) {
            return value;
        }

        @Override
        public String decode(String encoded) {
            return encoded;
        }
    };

    public static final SettingCodec<Boolean> BOOLEAN = new SettingCodec<Boolean>() {
        @Override
        public String encode(Boolean value) {
            return value.toString();
        }

        @Override
        public Boolean decode(String encoded) {
            if ("true".equalsIgnoreCase(encoded)) {
                return Boolean.TRUE;
            }
            if ("false".equalsIgnoreCase(encoded)) {
                return Boolean.FALSE;
            }
            throw new IllegalArgumentException("Invalid boolean value: " + encoded);
        }
    };

    public static final SettingCodec<Integer> INTEGER = new SettingCodec<Integer>() {
        @Override
        public String encode(Integer value) {
            return value.toString();
        }

        @Override
        public Integer decode(String encoded) {
            try {
                return Integer.valueOf(encoded);
            } catch (NumberFormatException error) {
                throw new IllegalArgumentException("Invalid integer value: " + encoded, error);
            }
        }
    };

    public static final SettingCodec<Double> DECIMAL = new SettingCodec<Double>() {
        @Override
        public String encode(Double value) {
            return value.toString();
        }

        @Override
        public Double decode(String encoded) {
            try {
                double value = Double.parseDouble(encoded);
                if (Double.isNaN(value) || Double.isInfinite(value)) {
                    throw new NumberFormatException("Value must be finite");
                }
                return value;
            } catch (NumberFormatException error) {
                throw new IllegalArgumentException("Invalid decimal value: " + encoded, error);
            }
        }
    };

    private SettingCodecs() {
    }
}
