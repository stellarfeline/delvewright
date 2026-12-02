// Dumps, for every blockstate of a pinned Minecraft server jar, the two facts the
// game answers per state that the `self` column of the behaviour table measures
// by, and per block the values a declared reading of `dump-block-behaviour.py`
// asks of the block's own object (spec-0148 §6.1).
//
//   fluid    `!BlockState.getFluidState().isEmpty()`: the state carries a fluid.
//   random   `BlockState.isRandomlyTicking()`: the game ticks the state at random.
//
// A probe is a chain of member reads starting at the block object: each step
// names a class and a field or a no-argument method of it; a step whose receiver
// is no instance of its class ends the probe with no value. An enum value is
// printed by its (obfuscated) constant name, which the driver maps back.
//
// This file hardcodes NO obfuscated name. Every class/member it touches is passed
// in on the command line, resolved from the official Mojang mappings for the same
// pin by `tools/maintenance/dump-block-behaviour.py`.
//
// argv:
//   0  out: one line per blockstate, "<BlockState.toString()>\t<fluid>\t<random>"
//   1  out: one line per block, "<Block.toString()>\t<label>=<value>\t..." for every probe with a value
//   2  SharedConstants class            3  .tryDetectVersion()
//   4  Bootstrap class                  5  .bootStrap()
//   6  Block class                      7  .BLOCK_STATE_REGISTRY
//   8  BlockBehaviour$BlockStateBase    9  .getFluidState()   10 .isRandomlyTicking()   11 .getBlock()
//  12  FluidState class                13  .isEmpty()
//  14.. probes, each "<label>=<f|m>:<class>:<member>[,<f|m>:<class>:<member>...]"
package dw;

import java.io.BufferedWriter;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public final class BehaviourDump {
    private BehaviourDump() {}

    private static Method noArg(String cls, String name) throws Exception {
        Method m = Class.forName(cls).getDeclaredMethod(name);
        m.setAccessible(true);
        return m;
    }

    private static Object staticField(String cls, String name) throws Exception {
        Field f = Class.forName(cls).getDeclaredField(name);
        f.setAccessible(true);
        return f.get(null);
    }

    /** One step of a probe: read a field or call a no-argument method of `cls`. */
    private static final class Step {
        final Class<?> cls;
        final Field field;
        final Method method;

        Step(String spec) throws Exception {
            String[] p = spec.split(":", 3);
            cls = Class.forName(p[1]);
            if (p[0].equals("f")) {
                field = findField(cls, p[2]);
                method = null;
            } else if (p[0].equals("m")) {
                field = null;
                method = findMethod(cls, p[2]);
            } else {
                throw new IllegalArgumentException("probe step kind " + p[0]);
            }
        }

        Object read(Object o) throws Exception {
            if (o == null || !cls.isInstance(o)) {
                return null;
            }
            return field != null ? field.get(o) : method.invoke(o);
        }
    }

    private static Field findField(Class<?> c, String name) throws Exception {
        for (Class<?> k = c; k != null; k = k.getSuperclass()) {
            for (Field f : k.getDeclaredFields()) {
                if (f.getName().equals(name)) {
                    f.setAccessible(true);
                    return f;
                }
            }
        }
        throw new IllegalStateException(c.getName() + " has no field " + name);
    }

    private static Method findMethod(Class<?> c, String name) throws Exception {
        Method found = null;
        for (Class<?> k = c; k != null && found == null; k = k.getSuperclass()) {
            for (Method m : k.getDeclaredMethods()) {
                if (m.getName().equals(name) && m.getParameterCount() == 0) {
                    if (found != null) {
                        throw new IllegalStateException(c.getName() + "." + name + "() is ambiguous");
                    }
                    found = m;
                }
            }
        }
        if (found == null) {
            throw new IllegalStateException(c.getName() + " has no method " + name + "()");
        }
        found.setAccessible(true);
        return found;
    }

    private static String show(Object v) {
        if (v instanceof Enum<?> e) {
            return e.getDeclaringClass().getName() + "." + e.name();
        }
        return String.valueOf(v);
    }

    public static void main(String[] a) throws Exception {
        noArg(a[2], a[3]).invoke(null); // SharedConstants.tryDetectVersion()
        noArg(a[4], a[5]).invoke(null); // Bootstrap.bootStrap()
        Object stateRegistry = staticField(a[6], a[7]); // Block.BLOCK_STATE_REGISTRY
        Method fluidState = noArg(a[8], a[9]);
        Method randomly = noArg(a[8], a[10]);
        Method getBlock = noArg(a[8], a[11]);
        Method fluidEmpty = noArg(a[12], a[13]);

        Map<String, List<Step>> probes = new LinkedHashMap<>();
        for (int i = 14; i < a.length; i++) {
            String[] kv = a[i].split("=", 2);
            List<Step> steps = new ArrayList<>();
            for (String s : kv[1].split(",")) {
                steps.add(new Step(s));
            }
            probes.put(kv[0], steps);
        }

        int states = 0;
        int fluids = 0;
        int randoms = 0;
        int probed = 0;
        Map<Object, String> blocks = new LinkedHashMap<>();
        PrintWriter out = new PrintWriter(new BufferedWriter(new FileWriter(a[0])));
        for (Object st : (Iterable<?>) stateRegistry) {
            boolean fluid = !(Boolean) fluidEmpty.invoke(fluidState.invoke(st));
            boolean random = (Boolean) randomly.invoke(st);
            out.println(st + "\t" + fluid + "\t" + random);
            states++;
            if (fluid) {
                fluids++;
            }
            if (random) {
                randoms++;
            }
            Object block = getBlock.invoke(st);
            if (!blocks.containsKey(block)) {
                StringBuilder line = new StringBuilder(block.toString());
                for (Map.Entry<String, List<Step>> p : probes.entrySet()) {
                    Object v = block;
                    for (Step s : p.getValue()) {
                        v = s.read(v);
                    }
                    if (v != null) {
                        line.append('\t').append(p.getKey()).append('=').append(show(v));
                        probed++;
                    }
                }
                blocks.put(block, line.toString());
            }
        }
        out.close();
        PrintWriter bout = new PrintWriter(new BufferedWriter(new FileWriter(a[1])));
        for (String line : blocks.values()) {
            bout.println(line);
        }
        bout.close();
        // The dumper's own binding count, so a truncated run cannot read as a clean
        // one. The driver asserts every number is non-zero.
        System.out.println("DUMPED states=" + states + " blocks=" + blocks.size() + " fluid-states=" + fluids
                + " random-states=" + randoms + " probe-values=" + probed);
    }
}
