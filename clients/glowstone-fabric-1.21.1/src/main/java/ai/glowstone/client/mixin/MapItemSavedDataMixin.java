package ai.glowstone.client.mixin;

import ai.glowstone.client.feature.WaypointFeature;
import net.minecraft.world.level.saveddata.maps.MapDecoration;
import net.minecraft.world.level.saveddata.maps.MapItemSavedData;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

import java.util.List;

/** Adds Glowstone waypoint pins to the decorations vanilla renders on map items. */
@Mixin(MapItemSavedData.class)
abstract class MapItemSavedDataMixin {
    @Inject(method = "getDecorations", at = @At("RETURN"), cancellable = true)
    private void glowstone$appendWaypointPins(
        CallbackInfoReturnable<Iterable<MapDecoration>> callback
    ) {
        callback.setReturnValue(WaypointFeature.appendMapDecorations(
            (MapItemSavedData) (Object) this,
            callback.getReturnValue()
        ));
    }
}
