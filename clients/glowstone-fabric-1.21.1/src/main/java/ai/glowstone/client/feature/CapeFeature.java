package ai.glowstone.client.feature;

import ai.glowstone.core.feature.ClientModule;
import ai.glowstone.core.feature.FeatureCategory;
import com.mojang.blaze3d.platform.NativeImage;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.AbstractClientPlayer;
import net.minecraft.client.renderer.texture.DynamicTexture;
import net.minecraft.resources.ResourceLocation;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Stream;

/**
 * Displays the active cape selected in Glowstone's launcher wardrobe.
 * PNG and animated GIF frames are read from the account's existing cape store.
 */
public final class CapeFeature extends ClientModule {
    private static final Logger LOGGER = LoggerFactory.getLogger("Glowstone/Capes");
    private static final Pattern FRAME_NAME = Pattern.compile("frame-\\d{3}\\.png");
    private static final Pattern NUMBER = Pattern.compile("\\d+");
    private static final List<CapeFrame> FRAMES = new ArrayList<CapeFrame>();

    private static CapeFeature instance;
    private static boolean loaded;
    private static long animationStartNanos;

    public CapeFeature() {
        super("custom_cape", "Custom Cape",
            "Shows the active PNG/GIF cape selected in the Glowstone launcher wardrobe.",
            FeatureCategory.VISUAL, true);
        instance = this;
    }

    /** Returns an animated cape texture for the local player, or null when none is selected. */
    public static ResourceLocation textureFor(AbstractClientPlayer player) {
        Minecraft minecraft = Minecraft.getInstance();
        CapeFeature feature = instance;
        if (feature == null || !feature.isEnabled() || player != minecraft.player) return null;

        loadCapeFrames(minecraft);
        if (FRAMES.isEmpty()) return null;

        long totalDuration = 0L;
        for (CapeFrame frame : FRAMES) totalDuration += frame.durationMs;
        if (totalDuration <= 0L) return FRAMES.get(0).texture;

        long elapsed = (System.nanoTime() - animationStartNanos) / 1_000_000L;
        long cursor = elapsed % totalDuration;
        for (CapeFrame frame : FRAMES) {
            if (cursor < frame.durationMs) return frame.texture;
            cursor -= frame.durationMs;
        }
        return FRAMES.get(FRAMES.size() - 1).texture;
    }

    private static synchronized void loadCapeFrames(Minecraft minecraft) {
        if (loaded) return;
        loaded = true;

        String configuredDirectory = System.getProperty("glowstone.cape.dir");
        if (configuredDirectory == null || configuredDirectory.isBlank()) return;
        Path directory;
        try {
            directory = Path.of(configuredDirectory);
        } catch (RuntimeException error) {
            LOGGER.warn("Invalid Glowstone cape directory.", error);
            return;
        }
        if (!Files.isDirectory(directory)) {
            LOGGER.warn("Selected cape directory does not exist: {}", directory);
            return;
        }

        List<Path> imageFiles = new ArrayList<Path>();
        try (Stream<Path> entries = Files.list(directory)) {
            entries.filter(path -> FRAME_NAME.matcher(path.getFileName().toString()).matches())
                .forEach(imageFiles::add);
        } catch (IOException error) {
            LOGGER.warn("Could not list selected cape frames.", error);
            return;
        }
        imageFiles.sort(Comparator.comparing(path -> path.getFileName().toString()));
        List<Integer> durations = readDurations(directory.resolve("durations.json"));

        int frameIndex = 0;
        for (Path imagePath : imageFiles) {
            try (InputStream input = Files.newInputStream(imagePath)) {
                NativeImage image = NativeImage.read(input);
                int width = image.getWidth();
                int height = image.getHeight();
                if (width < 64 || height < 32 || width > 1024 || height > 512 || width != height * 2) {
                    image.close();
                    LOGGER.warn("Ignoring cape frame with unsupported dimensions: {}x{}", width, height);
                    continue;
                }

                DynamicTexture texture = new DynamicTexture(image);
                ResourceLocation location = minecraft.getTextureManager().register(
                    "glowstone_cape_" + frameIndex, texture
                );
                int duration = frameIndex < durations.size() ? durations.get(frameIndex) : 100;
                FRAMES.add(new CapeFrame(location, Math.max(40, Math.min(10_000, duration))));
                frameIndex++;
            } catch (IOException | RuntimeException error) {
                LOGGER.warn("Could not load cape frame {}.", imagePath, error);
            }
        }

        animationStartNanos = System.nanoTime();
        if (FRAMES.isEmpty()) {
            LOGGER.warn("No usable frames found in the selected Glowstone cape.");
        } else {
            LOGGER.info("Loaded {} frame(s) from the active Glowstone cape.", FRAMES.size());
        }
    }

    private static List<Integer> readDurations(Path path) {
        List<Integer> values = new ArrayList<Integer>();
        if (!Files.isRegularFile(path)) return values;
        try {
            String json = Files.readString(path);
            Matcher matcher = NUMBER.matcher(json);
            while (matcher.find() && values.size() < 120) {
                try {
                    values.add(Integer.parseInt(matcher.group()));
                } catch (NumberFormatException ignored) {
                    values.add(100);
                }
            }
        } catch (IOException error) {
            LOGGER.warn("Could not read cape frame timings; using default timing.", error);
        }
        return values;
    }

    @Override
    protected void onInitialize() {
        // Textures are loaded lazily on the render thread when the local skin is requested.
    }

    private static final class CapeFrame {
        private final ResourceLocation texture;
        private final int durationMs;

        private CapeFrame(ResourceLocation texture, int durationMs) {
            this.texture = texture;
            this.durationMs = durationMs;
        }
    }
}
