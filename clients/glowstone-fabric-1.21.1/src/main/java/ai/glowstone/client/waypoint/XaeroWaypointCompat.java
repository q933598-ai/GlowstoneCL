package ai.glowstone.client.waypoint;

import ai.glowstone.client.GlowstoneClient;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.Minecraft;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import java.lang.reflect.Constructor;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.util.ArrayList;
import java.util.Collection;
import java.util.Iterator;
import java.util.List;

/**
 * Optional bridge to Xaero's Minimap. Xaero does not expose a stable public
 * waypoint API, so every interaction is isolated behind reflection and the
 * client remains fully usable when Xaero is absent or changes its internals.
 */
public final class XaeroWaypointCompat {
    private static final Logger LOGGER = LoggerFactory.getLogger("Glowstone/Xaero");
    private static final String WAYPOINT_PREFIX = "[Glowstone] ";
    private static final String WAYPOINT_SYMBOL = "◆";
    private static final int WAYPOINT_COLOR = 5;

    private static int tickCounter;
    private static Object previousManager;
    private static Object previousSet;
    private static String previousSignature;
    private static boolean warned;

    private XaeroWaypointCompat() {
    }

    public static void tick(Minecraft minecraft) {
        if (++tickCounter % 20 != 0) return;
        if (minecraft == null || minecraft.player == null || minecraft.level == null) return;

        FabricLoader loader = FabricLoader.getInstance();
        if (!loader.isModLoaded("xaerominimap")
            && !loader.isModLoaded("xaerominimapfair")) {
            previousManager = null;
            previousSet = null;
            previousSignature = null;
            return;
        }

        try {
            synchronize(minecraft);
        } catch (ReflectiveOperationException | RuntimeException | LinkageError error) {
            if (!warned) {
                LOGGER.warn("Could not synchronize Glowstone waypoints with Xaero's Minimap. "
                    + "World waypoints remain available in Glowstone.", error);
                warned = true;
            }
        }
    }

    private static void synchronize(Minecraft minecraft) throws ReflectiveOperationException {
        ClassLoader classLoader = XaeroWaypointCompat.class.getClassLoader();
        Class<?> sessionClass = Class.forName(
            "xaero.common.XaeroMinimapSession", true, classLoader);
        Object session = invokeStaticNoArgs(sessionClass, "getCurrentSession");
        if (session == null) return;

        Object manager = readProperty(session, "waypointsManager");
        if (manager == null) return;

        Object currentWorld = readProperty(manager, "currentWorld");
        if (currentWorld == null) return;

        String dimension = minecraft.level.dimension().location().toString();
        Object container = readProperty(currentWorld, "container");
        Object subName = readProperty(container, "subName");
        if (subName != null && !sameDimension(dimension, subName.toString())) return;

        Object currentSet = readProperty(currentWorld, "currentSet");
        if (currentSet == null) return;

        Object rawList = readProperty(currentSet, "list");
        if (!(rawList instanceof Collection<?>)) return;

        @SuppressWarnings("unchecked")
        Collection<Object> waypointList = (Collection<Object>) rawList;

        List<WaypointManager.Waypoint> localWaypoints = new ArrayList<WaypointManager.Waypoint>();
        if (GlowstoneClient.isModuleEnabled("waypoints")) {
            for (WaypointManager.Waypoint waypoint : WaypointManager.all()) {
                if (sameDimension(dimension, waypoint.dimension())) {
                    localWaypoints.add(waypoint);
                }
            }
        }

        String signature = signature(dimension, localWaypoints);
        if (manager == previousManager && currentSet == previousSet
            && signature.equals(previousSignature)) {
            return;
        }

        List<Object> newEntries = new ArrayList<Object>(localWaypoints.size());
        Class<?> waypointClass = Class.forName(
            "xaero.common.minimap.waypoints.Waypoint", true, classLoader);
        for (WaypointManager.Waypoint waypoint : localWaypoints) {
            newEntries.add(createWaypoint(waypointClass, waypoint));
        }

        boolean changed = false;
        Iterator<Object> iterator = waypointList.iterator();
        while (iterator.hasNext()) {
            Object existing = iterator.next();
            Object rawName = readProperty(existing, "name");
            if (rawName != null && rawName.toString().startsWith(WAYPOINT_PREFIX)) {
                iterator.remove();
                changed = true;
            }
        }
        if (!newEntries.isEmpty()) {
            waypointList.addAll(newEntries);
            changed = true;
        }

        if (changed) {
            saveXaeroWaypoints(manager, classLoader);
        }

        previousManager = manager;
        previousSet = currentSet;
        previousSignature = signature;
        LOGGER.debug("Synchronized {} Glowstone waypoint(s) with Xaero's Minimap.",
            newEntries.size());
    }

    private static Object createWaypoint(
        Class<?> waypointClass, WaypointManager.Waypoint waypoint
    ) throws ReflectiveOperationException {
        int x = (int) Math.floor(waypoint.x());
        int y = (int) Math.floor(waypoint.y());
        int z = (int) Math.floor(waypoint.z());
        String name = WAYPOINT_PREFIX + waypoint.name();

        for (Constructor<?> constructor : waypointClass.getDeclaredConstructors()) {
            Class<?>[] types = constructor.getParameterTypes();
            if (types.length == 8
                && types[0] == int.class && types[1] == int.class && types[2] == int.class
                && types[3] == String.class && types[4] == String.class
                && types[5] == int.class && types[6] == int.class
                && types[7] == boolean.class) {
                constructor.setAccessible(true);
                return constructor.newInstance(
                    x, y, z, name, WAYPOINT_SYMBOL, WAYPOINT_COLOR, 0, false);
            }
        }

        throw new NoSuchMethodException("Xaero Waypoint(int,int,int,String,String,int,int,boolean)");
    }

    private static void saveXaeroWaypoints(Object manager, ClassLoader classLoader)
        throws ReflectiveOperationException {
        Class<?> minimapClass = Class.forName("xaero.minimap.XaeroMinimap", true, classLoader);
        Object minimap = readStaticField(minimapClass, "instance");
        if (minimap == null) throw new NoSuchFieldException("XaeroMinimap.instance");

        Object settings = readProperty(minimap, "settings");
        if (settings == null) throw new NoSuchFieldException("XaeroMinimap.settings");

        for (Class<?> current = settings.getClass(); current != null; current = current.getSuperclass()) {
            for (Method method : current.getDeclaredMethods()) {
                if (!method.getName().equals("saveAllWaypoints")
                    || method.getParameterCount() != 1
                    || !method.getParameterTypes()[0].isInstance(manager)) {
                    continue;
                }
                method.setAccessible(true);
                method.invoke(settings, manager);
                return;
            }
        }
        throw new NoSuchMethodException("Xaero settings.saveAllWaypoints(WaypointsManager)");
    }

    private static Object invokeStaticNoArgs(Class<?> type, String name)
        throws ReflectiveOperationException {
        for (Class<?> current = type; current != null; current = current.getSuperclass()) {
            for (Method method : current.getDeclaredMethods()) {
                if (method.getName().equals(name) && method.getParameterCount() == 0) {
                    method.setAccessible(true);
                    return method.invoke(null);
                }
            }
        }
        throw new NoSuchMethodException(type.getName() + "." + name + "()");
    }

    private static Object readProperty(Object target, String property)
        throws ReflectiveOperationException {
        if (target == null) return null;
        String suffix = Character.toUpperCase(property.charAt(0)) + property.substring(1);
        String[] methodNames = {"get" + suffix, "is" + suffix, property};

        for (Class<?> current = target.getClass(); current != null; current = current.getSuperclass()) {
            for (String methodName : methodNames) {
                for (Method method : current.getDeclaredMethods()) {
                    if (method.getName().equals(methodName) && method.getParameterCount() == 0) {
                        method.setAccessible(true);
                        return method.invoke(target);
                    }
                }
            }
        }

        for (Class<?> current = target.getClass(); current != null; current = current.getSuperclass()) {
            try {
                Field field = current.getDeclaredField(property);
                field.setAccessible(true);
                return field.get(target);
            } catch (NoSuchFieldException ignored) {
                // Check the next superclass.
            }
        }
        return null;
    }

    private static Object readStaticField(Class<?> type, String name)
        throws ReflectiveOperationException {
        for (Class<?> current = type; current != null; current = current.getSuperclass()) {
            try {
                Field field = current.getDeclaredField(name);
                field.setAccessible(true);
                return field.get(null);
            } catch (NoSuchFieldException ignored) {
                // Check the next superclass.
            }
        }
        return null;
    }

    private static boolean sameDimension(String first, String second) {
        if (first.equals(second)) return true;
        String firstPath = first.substring(first.lastIndexOf(':') + 1);
        String secondPath = second.substring(second.lastIndexOf(':') + 1);
        return firstPath.equals(secondPath);
    }

    private static String signature(
        String dimension, List<WaypointManager.Waypoint> waypoints
    ) {
        StringBuilder builder = new StringBuilder(dimension);
        for (WaypointManager.Waypoint waypoint : waypoints) {
            builder.append('|').append(waypoint.name())
                .append('@').append(waypoint.x())
                .append(',').append(waypoint.y())
                .append(',').append(waypoint.z());
        }
        return builder.toString();
    }
}
