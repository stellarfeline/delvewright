// Dumps, for every item of a pinned Minecraft server jar's item registry, the
// behaviour the game's dispenser gives it — for
// `tools/maintenance/dump-dispenser-acts.py` (spec-0146 §7).
//
//   behaviour  the class of `DispenserBlock.DISPENSER_REGISTRY.get(item)` when the
//              map holds the item ("registry"), else the class of
//              `DispenserBlock.getDefaultDispenseMethod(new ItemStack(item))`
//              ("default") — the two branches of `DispenserBlock.getDispenseMethod`
//              for an item the world's features enable.
//   item chain the item's class and its ancestors below `Item`'s superclass, most
//              derived first, so the driver can say which class declares a method.
//
// This file hardcodes NO obfuscated name. Every class/member it touches is passed
// in on the command line, resolved from the official Mojang mappings for the same
// pin by `tools/maintenance/dump-dispenser-acts.py`.
//
// argv:
//   0  out: one line per item, "<id>\t<item class chain>\t<behaviour class>\t<registry|default>"
//   1  SharedConstants class            2  .tryDetectVersion()
//   3  Bootstrap class                  4  .bootStrap()
//   5  BuiltInRegistries class          6  .ITEM
//   7  Registry interface               8  .getKey(Object)
//   9  DispenserBlock class            10  .DISPENSER_REGISTRY   11  .getDefaultDispenseMethod(ItemStack)
//  12  ItemStack class                 13  ItemLike interface
//  14  Item class (the chain's last element)
package dw;

import java.io.BufferedWriter;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.lang.reflect.Constructor;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.util.Map;
import java.util.TreeMap;

public final class DispenserActDump {
    private DispenserActDump() {}

    private static Object staticField(String cls, String name) throws Exception {
        Field f = Class.forName(cls).getDeclaredField(name);
        f.setAccessible(true);
        return f.get(null);
    }

    /** The one declared method of `cls` called `name` whose only parameter is `param`. */
    private static Method oneArg(String cls, String name, Class<?> param) throws Exception {
        Method found = null;
        for (Method m : Class.forName(cls).getDeclaredMethods()) {
            if (m.getName().equals(name) && m.getParameterCount() == 1 && m.getParameterTypes()[0] == param) {
                if (found != null) {
                    throw new IllegalStateException(cls + "." + name + "(" + param.getName() + ") is ambiguous");
                }
                found = m;
            }
        }
        if (found == null) {
            throw new IllegalStateException(cls + "." + name + "(" + param.getName() + ") not found");
        }
        found.setAccessible(true);
        return found;
    }

    /** A class name that is the same on every run: a hidden (lambda) class is named by its host. */
    private static String name(Class<?> c) {
        if (c.isHidden()) {
            String n = c.getName();
            int cut = n.indexOf("$$Lambda");
            return (cut < 0 ? n : n.substring(0, cut)) + "$$Lambda";
        }
        return c.getName();
    }

    private static String chain(Class<?> c, Class<?> last) {
        StringBuilder s = new StringBuilder();
        for (Class<?> k = c; k != null; k = k.getSuperclass()) {
            if (s.length() > 0) {
                s.append(',');
            }
            s.append(k.getName());
            if (k == last) {
                return s.toString();
            }
        }
        throw new IllegalStateException(c.getName() + " does not extend " + last.getName());
    }

    public static void main(String[] a) throws Exception {
        Method detect = Class.forName(a[1]).getDeclaredMethod(a[2]);
        detect.setAccessible(true);
        detect.invoke(null);
        Method boot = Class.forName(a[3]).getDeclaredMethod(a[4]);
        boot.setAccessible(true);
        boot.invoke(null);

        Object items = staticField(a[5], a[6]);
        Method getKey = oneArg(a[7], a[8], Object.class);
        Map<?, ?> registry = (Map<?, ?>) staticField(a[9], a[10]);
        Class<?> stack = Class.forName(a[12]);
        Method fallback = oneArg(a[9], a[11], stack);
        Class<?> itemLike = Class.forName(a[13]);
        Constructor<?> stackOf = stack.getDeclaredConstructor(itemLike);
        stackOf.setAccessible(true);
        Class<?> itemClass = Class.forName(a[14]);

        Map<String, String> rows = new TreeMap<>();
        int mapped = 0;
        int defaulted = 0;
        for (Object item : (Iterable<?>) items) {
            String id = String.valueOf(getKey.invoke(items, item));
            Object b = registry.get(item);
            String source;
            if (b != null) {
                source = "registry";
                mapped++;
            } else {
                b = fallback.invoke(null, stackOf.newInstance(item));
                source = "default";
                defaulted++;
            }
            String row = id + "\t" + chain(item.getClass(), itemClass) + "\t" + name(b.getClass()) + "\t" + source;
            if (rows.put(id, row) != null) {
                throw new IllegalStateException("item id " + id + " seen twice");
            }
        }
        PrintWriter out = new PrintWriter(new BufferedWriter(new FileWriter(a[0])));
        for (String row : rows.values()) {
            out.println(row);
        }
        out.close();
        // The dumper's own binding count, so a truncated run cannot read as a clean
        // one. The driver asserts every number is non-zero.
        System.out.println("DUMPED items=" + rows.size() + " registry=" + mapped + " default=" + defaulted
                + " map-size=" + registry.size());
    }
}
