package dw;

import java.io.PrintWriter;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

/**
 * Ask the pinned Minecraft server jar, per entity type, the two facts the body
 * table's measures read at run time (spec-0148 §8.1): its mob category, and
 * whether its default attribute supplier carries {@code minecraft:attack_damage}
 * ({@code DefaultAttributes#hasSupplier}, then {@code AttributeSupplier#hasAttribute}
 * of {@code Attributes.ATTACK_DAMAGE}). The caller writes the table; this dumper
 * decides nothing.
 *
 * <p>Every obfuscated name is passed in, resolved from the official mappings for
 * the same pin by {@code tools/maintenance/dump-body-classes.py} — none is
 * written down here.
 *
 * <p>Output: one TSV row per entity type, {@code <id>\t<category>\t<attack:true|false>}.
 */
public final class BodyClassDump {
    private BodyClassDump() {}

    /** The method {@code name} of {@code c} taking no argument. */
    private static Method named(Class<?> c, String name) throws NoSuchMethodException {
        Method m = c.getDeclaredMethod(name);
        m.setAccessible(true);
        return m;
    }

    /** The one method {@code name} of {@code c} whose single parameter takes {@code arg}. */
    private static Method taking(Class<?> c, String name, Object arg) throws NoSuchMethodException {
        Method found = null;
        for (Method m : c.getDeclaredMethods()) {
            if (m.getName().equals(name) && m.getParameterCount() == 1
                    && m.getParameterTypes()[0].isInstance(arg)) {
                if (found != null) {
                    throw new NoSuchMethodException(c.getName() + "." + name + " is ambiguous");
                }
                found = m;
            }
        }
        if (found == null) {
            throw new NoSuchMethodException(c.getName() + "." + name + "(1)");
        }
        found.setAccessible(true);
        return found;
    }

    public static void main(String[] args) throws Exception {
        int i = 0;
        String out = args[i++];
        String cShared = args[i++], mDetect = args[i++];
        String cBootstrap = args[i++], mBoot = args[i++];
        String cBuiltIn = args[i++], fEntityType = args[i++];
        String cRegistry = args[i++], mGetKey = args[i++];
        String cEntityType = args[i++], mCategory = args[i++];
        String cCategory = args[i++], mCategoryName = args[i++];
        String cDefaults = args[i++], mHasSupplier = args[i++], mSupplier = args[i++];
        String cSupplier = args[i++], mHas = args[i++];
        String cAttributes = args[i++], fAttack = args[i++];

        named(Class.forName(cShared), mDetect).invoke(null);
        named(Class.forName(cBootstrap), mBoot).invoke(null);

        Field reg = Class.forName(cBuiltIn).getDeclaredField(fEntityType);
        reg.setAccessible(true);
        Object registry = reg.get(null);
        Method getKey = Class.forName(cRegistry).getMethod(mGetKey, Object.class);
        getKey.setAccessible(true);
        Method category = named(Class.forName(cEntityType), mCategory);
        Method categoryName = named(Class.forName(cCategory), mCategoryName);
        Class<?> defaults = Class.forName(cDefaults);
        Field attackField = Class.forName(cAttributes).getDeclaredField(fAttack);
        attackField.setAccessible(true);
        Object attack = attackField.get(null);
        Object anyType = ((Iterable<?>) registry).iterator().next();
        Method hasSupplier = taking(defaults, mHasSupplier, anyType);
        Method supplier = taking(defaults, mSupplier, anyType);
        Method has = taking(Class.forName(cSupplier), mHas, attack);

        List<String> rows = new ArrayList<>();
        int total = 0;
        int attacking = 0;
        for (Object type : (Iterable<?>) registry) {
            total++;
            boolean hits = false;
            if ((Boolean) hasSupplier.invoke(null, type)) {
                hits = (Boolean) has.invoke(supplier.invoke(null, type), attack);
            }
            if (hits) {
                attacking++;
            }
            rows.add(getKey.invoke(registry, type) + "\t" + categoryName.invoke(category.invoke(type)) + "\t" + hits);
        }
        rows.sort(String::compareTo);
        try (PrintWriter w = new PrintWriter(out, StandardCharsets.UTF_8)) {
            for (String r : rows) {
                w.println(r);
            }
        }
        // The dumper's own binding count; the driver asserts both are non-zero.
        System.out.println("DUMPED types=" + total + " attack-damage=" + attacking);
    }
}
