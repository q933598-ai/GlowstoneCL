package ai.glowstone.client.waypoint;

import ai.glowstone.client.GlowstoneClient;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.Minecraft;
import net.minecraft.resources.ResourceKey;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import java.lang.reflect.Constructor;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.util.ArrayList;
import java.util.Collection;
import java.util.List;

/**
 * Optional bridge to Xaero's Minimap. Xaero has no stable public waypoint API;
 * this adapter supports the modern MinimapSession/MinimapWorld API and the
 * legacy WaypointsManager API while keeping Xaero an optional dependency.
 */
public final class XaeroWaypointCompat {
    private static final Logger LOGGER = LoggerFactory.getLogger("Glowstone/Xaero");
    private static final String WAYPOINT_PREFIX = "[Glowstone] ";
    private static final String WAYPOINT_SYMBOL = "◆";
    private static final int WAYPOINT_COLOR = 5;

    private static int tickCounter;
    private static Object previousOwner;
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
            previousOwner = null;
            previousSet = null;
            previousSignature = null;
            return;
        }

        try {
            if (!synchronizeModern(minecraft)) {
                synchronizeLegacy(minecraft);
            }
        } catch (ReflectiveOperationException | RuntimeException | LinkageError error) {
            if (!warned) {
                LOGGER.warn("Could not sync Glowstone waypoints with Xaero's Minimap. "
                    + "Glowstone's own world markers remain available.", error);
                warned = true;
            }
        }
    }

    /**
     * Xaero 25.2+ stores waypoints per MinimapWorld and active WaypointSet.
     * This is the same world/set path used by current Xaero integrations.
     */
    private static boolean synchronizeModern(Minecraft minecraft)
        throws ReflectiveOperationException {
        ClassLoader loader = XaeroWaypointCompat.class.getClassLoader();
        Class<?> builtInModules;
        try {
            builtInModules = Class.forName(
                "xaero.hud.minimap.BuiltInHudModules", false, loader);
        } catch (ClassNotFoundException missingModernApi) {
            return false;
        }

        Object minimapModule = readStaticField(builtInModules, "MINIMAP");
        if (minimapModule == null) return false;

        Object session = invokeNoArgs(minimapModule, "getCurrentSession");
        if (session == null) return false;

        Object worldManager = invokeNoArgs(session, "getWorldManager");
        Object worldState = invokeNoArgs(session, "getWorldState");
        Object dimensionHelper = invokeNoArgs(session, "getDimensionHelper");
        if (worldManager == null || worldState == null || dimensionHelper == null) return false;

        ResourceKey<?> dimension = minecraft.level.dimension();
        Object dimensionDirectory = invoke(dimensionHelper, "getDimensionDirectoryName", dimension);
        Object rootPath = invokeNoArgs(worldState, "getAutoRootContainerPath");
        if (dimensionDirectory == null || rootPath == null) return false;

        Object worldPath = invoke(rootPath, "resolve", dimensionDirectory.toString());
        Object autoWorldPath = invokeNoArgs(worldState, "getAutoWorldPath");
        if (autoWorldPath != null) {
            Object lastNode = invokeNoArgs(autoWorldPath, "getLastNode");
            if (lastNode != null) {
                worldPath = invoke(worldPath, "resolve", lastNode.toString());
            }
        }

        Object waypointWorld = invoke(worldManager, "getWorld", worldPath);
        if (waypointWorld == null) return false;

        Object waypointSet = invoke(waypointWorld, "getWaypointSet", "gui.xaero_default");
        if (waypointSet == null) {
            waypointSet = invokeNoArgs(waypointWorld, "getCurrentWaypointSet");
        }
        if (waypointSet == null) return false;

        List<WaypointManager.Waypoint> localWaypoints = currentDimensionWaypoints(minecraft);
        String signature = signature(dimension.location().toString(), localWaypoints);
        if (waypointWorld == previousOwner && waypointSet == previousSet
            && signature.equals(previousSignature)) {
            return true;
        }

        Class<?> waypointClass = Class.forName(
            "xaero.common.minimap.waypoints.Waypoint", true, loader);
        synchronizeSet(waypointSet, waypointClass, localWaypoints);
        if (waypointWorld != null) {
            saveModernWorld(waypointWorld);
        }

        previousOwner = waypointWorld;
        previousSet = waypointSet;
        previousSignature = signature;
        LOGGER.debug("Synced {} Glowstone waypoint(s) to Xaero's active map set.",
            localWaypoints.size());
        return true;
    }

    private static void synchronizeSet(
        Object waypointSet,
        Class<?> waypointClass,
        List<WaypointManager.Waypoint> localWaypoints
    ) throws ReflectiveOperationException {
        removeOurWaypoints(waypointSet);

        for (WaypointManager.Waypoint waypoint : localWaypoints) {
            Object xaeroWaypoint = createWaypoint(waypointClass, waypoint);
            invoke(waypointSet, "add", xaeroWaypoint);
        }
    }

    private static void removeOurWaypoints(Object waypointSet) throws ReflectiveOperationException {
        Object rawWaypoints = invokeNoArgs(waypointSet, "getWaypoints");
        if (rawWaypoints instanceof List<?>) {
            List<?> entries = (List<?>) rawWaypoints;
            for (int index = entries.size() - 1; index >= 0; index--) {
                Object entry = entries.get(index);
                Object name = invokeNoArgs(entry, "getName");
                if (name != null && name.toString().startsWith(WAYPOINT_PREFIX)) {
                    invoke(waypointSet, "remove", index);
                }
            }
            return;
        }

        if (rawWaypoints instanceof Collection<?>) {
            Collection<?> entries = (Collection<?>) rawWaypoints;
            List<Object> remove = new ArrayList<Object>();
            for (Object entry : entries) {
                Object name = invokeNoArgs(entry, "getName");
                if (name != null && name.toString().startsWith(WAYPOINT_PREFIX)) {
                    remove.add(entry);
                }
            }
            for (Object entry : remove) {
                ((Collection<?>) entries).remove(entry);
            }
        }
    }

    private static void saveModernWorld(Object waypointWorld) throws ReflectiveOperationException {
        Object container = invokeNoArgs(waypointWorld, "getContainer");
        Object session = invokeNoArgs(container, "getSession");
        Object worldManagerIo = invokeNoArgs(session, "getWorldManagerIO");
        if (worldManagerIo != null) {
            invoke(worldManagerIo, "saveWorld", waypointWorld);
        }
    }

    /** Older Xaero builds use the original session/manager structure. */
    private static void synchronizeLegacy(Minecraft minecraft)
        throws ReflectiveOperationException {
        ClassLoader loader = XaeroWaypointCompat.class.getClassLoader();
        Class<?> sessionClass;
        try {
            sessionClass = Class.forName("xaero.common.XaeroMinimapSession", true, loader);
        } catch (ClassNotFoundException missingLegacyApi) {
            return;
        }

        Object session = invokeStaticNoArgs(sessionClass, "getCurrentSession");
        if (session == null) return;
        Object manager = readProperty(session, "waypointsManager");
        Object currentWorld = readProperty(manager, "currentWorld");
        Object currentSet = readProperty(currentWorld, "currentSet");
        Object rawList = readProperty(currentSet, "list");
        if (!(rawList instanceof Collection<?>)) return;

        @SuppressWarnings("unchecked")
        Collection<Object> waypointList = (Collection<Object>) rawList;
        List<WaypointManager.Waypoint> localWaypoints = currentDimensionWaypoints(minecraft);
        String signature = signature(minecraft.level.dimension().location().toString(), localWaypoints);

        if (manager == previousOwner && currentSet == previousSet
            && signature.equals(previousSignature)) {
            return;
        }

        waypointList.removeIf(entry -> {
            try {
                Object name = readProperty(entry, "name");
                return name != null && name.toString().startsWith(WAYPOINT_PREFIX);
            } catch (ReflectiveOperationException ignored) {
                return false;
            }
        });

        Class<?> waypointClass = Class.forName(
            "xaero.common.minimap.waypoints.Waypoint", true, loader);
        for (WaypointManager.Waypoint waypoint : localWaypoints) {
            waypointList.add(createWaypoint(waypointClass, waypoint));
        }

        Class<?> minimapClass = Class.forName("xaero.minimap.XaeroMinimap", true, loader);
        Object minimap = readStaticField(minimapClass, "instance");
        Object settings = readProperty(minimap, "settings");
        invoke(settings, "saveAllWaypoints", manager);

        previousOwner = manager;
        previousSet = currentSet;
        previousSignature = signature;
    }

    private static List<WaypointManager.Waypoint> currentDimensionWaypoints(Minecraft minecraft) {
        ArrayList<WaypointManager.Waypoint> result = new ArrayList<WaypointManager.Waypoint>();
        if (!GlowstoneClient.isModuleEnabled("waypoints")) return result;

        String currentDimension = minecraft.level.dimension().location().toString();
        for (WaypointManager.Waypoint waypoint : WaypointManager.all()) {
            if (sameDimension(currentDimension, waypoint.dimension())) {
                result.add(waypoint);
            }
        }
        return result;
    }

    private static Object createWaypoint(
        Class<?> waypointClass, WaypointManager.Waypoint waypoint
    ) throws ReflectiveOperationException {
        int x = (int) Math.floor(waypoint.x());
        int y = (int) Math.floor(waypoint.y());
        int z = (int) Math.floor(waypoint.z());
        String name = WAYPOINT_PREFIX + waypoint.name();

        // Xaero 25.2+ constructor.
        for (Constructor<?> constructor : waypointClass.getDeclaredConstructors()) {
            Class<?>[] types = constructor.getParameterTypes();
            if (types.length == 6
                && types[0] == int.class && types[1] == int.class && types[2] == int.class
                && types[3] == String.class && types[4] == String.class
                && types[5] == int.class) {
                constructor.setAccessible(true);
                return constructor.newInstance(x, y, z, name, WAYPOINT_SYMBOL, WAYPOINT_COLOR);
            }
        }

        // Legacy Xaero constructor used by older releases.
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

        throw new NoSuchMethodException("Unsupported Xaero Waypoint constructor");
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

    private static Object invokeNoArgs(Object target, String name)
        throws ReflectiveOperationException {
        if (target == null) return null;
        return invoke(target, name);
    }

    private static Object invoke(Object target, String name, Object... args)
        throws ReflectiveOperationException {
        if (target == null) throw new IllegalStateException("Cannot call " + name + " on null");
        for (Class<?> current = target.getClass(); current != null; current = current.getSuperclass()) {
            for (Method method : current.getDeclaredMethods()) {
                if (!method.getName().equals(name)
                    || method.getParameterCount() != args.length
                    || !parametersMatch(method.getParameterTypes(), args)) {
                    continue;
                }
                method.setAccessible(true);
                return method.invoke(target, args);
            }
        }
        throw new NoSuchMethodException(target.getClass().getName() + "." + name);
    }

    private static boolean parametersMatch(Class<?>[] parameters, Object[] args) {
        for (int index = 0; index < parameters.length; index++) {
            if (args[index] == null) {
                if (parameters[index].isPrimitive()) return false;
            } else if (!wrap(parameters[index]).isAssignableFrom(args[index].getClass())) {
                return false;
            }
        }
        return true;
    }

    private static Class<?> wrap(Class<?> type) {
        if (!type.isPrimitive()) return type;
        if (type == int.class) return Integer.class;
        if (type == long.class) return Long.class;
        if (type == boolean.class) return Boolean.class;
        if (type == float.class) return Float.class;
        if (type == double.class) return Double.class;
        if (type == short.class) return Short.class;
        if (type == byte.class) return Byte.class;
        if (type == char.class) return Character.class;
        return type;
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
