package dw;

import java.io.PrintWriter;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

/**
 * Ask the pinned Minecraft server jar which items are of a class whose use in the air places
 * a block.
 *
 * <p>For every registered item it reports the registry key when the item is an instance of the
 * class named on the command line ({@code PlaceOnWaterBlockItem}: it places its block on the
 * water it is aimed at, past the adventure-mode refusal of a use on a block). The caller writes
 * the table; this dumper decides nothing. Every obfuscated name is passed in, resolved from the
 * official mappings for the same pin.
 *
 * <p>Output: one row per item, {@code <id>}, sorted.
 */
public final class PlaceUseDump {
    public static void main(String[] args) throws Exception {
        int i = 0;
        String out = args[i++];
        String cShared = args[i++], mDetect = args[i++];
        String cBootstrap = args[i++], mBoot = args[i++];
        String cBuiltIn = args[i++], fItem = args[i++];
        String cRegistry = args[i++], mGetKey = args[i++];
        String cPlacer = args[i++];

        Method detect = Class.forName(cShared).getDeclaredMethod(mDetect);
        detect.setAccessible(true);
        detect.invoke(null);
        Method boot = Class.forName(cBootstrap).getDeclaredMethod(mBoot);
        boot.setAccessible(true);
        boot.invoke(null);

        Field reg = Class.forName(cBuiltIn).getDeclaredField(fItem);
        reg.setAccessible(true);
        Object registry = reg.get(null);
        Method getKey = Class.forName(cRegistry).getMethod(mGetKey, Object.class);
        getKey.setAccessible(true);
        Class<?> placer = Class.forName(cPlacer);

        List<String> rows = new ArrayList<>();
        int total = 0;
        for (Object it : (Iterable<?>) registry) {
            total++;
            if (placer.isInstance(it)) rows.add(String.valueOf(getKey.invoke(registry, it)));
        }
        rows.sort(String::compareTo);
        try (PrintWriter w = new PrintWriter(out, StandardCharsets.UTF_8)) {
            for (String r : rows) w.println(r);
        }
        System.out.println("DUMPED items=" + total + " placing=" + rows.size());
    }
}
