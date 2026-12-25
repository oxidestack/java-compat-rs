import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.TreeMap;

/**
 * Records the character names `Character.codePointOf` resolves (what `\N{name}` uses in java.util.regex): for every
 * code point with a `Character.getName`, the name and the code point `codePointOf` returns for it. Names that
 * `codePointOf` does not resolve (the "CJK UNIFIED IDEOGRAPHS 4E00" block-and-hex fallbacks) are left out.
 * Usage: `java NameTable.java <names-file> <ranges-file>`.
 * The names file is `NAME<TAB>HEX` lines sorted by name: the names `Character.getName` gives that are not the
 * fallback "BLOCK NAME" + " " + hex form. `codePointOf` accepts a fallback form exactly when it equals `getName(cp)`
 * (checked over all code points); the ranges file lists the code points that have one, as `START END BLOCK NAME`
 * lines (hex bounds, split at block boundaries).
 */
public class NameTable {
    public static void main(String[] args) throws IOException {
        Map<String, Integer> names = new TreeMap<>();
        for (int cp = 0; cp <= Character.MAX_CODE_POINT; cp++) {
            String name = Character.getName(cp);
            if (name == null || name.equals(fallback(cp))) continue;
            int back;
            try {
                back = Character.codePointOf(name);
            } catch (IllegalArgumentException e) {
                continue;
            }
            for (int i = 0; i < name.length(); i++) {
                if (name.charAt(i) < 0x20 || name.charAt(i) > 0x7e) throw new IllegalStateException(name);
            }
            names.put(name, back);
        }
        StringBuilder out = new StringBuilder();
        for (Map.Entry<String, Integer> e : names.entrySet()) {
            out.append(e.getKey()).append('\t').append(Integer.toHexString(e.getValue()).toUpperCase()).append('\n');
        }
        Files.write(Path.of(args[0]), out.toString().getBytes(StandardCharsets.US_ASCII));
        StringBuilder ranges = new StringBuilder();
        int start = -1;
        for (int cp = 0; cp <= Character.MAX_CODE_POINT + 1; cp++) {
            boolean in = cp <= Character.MAX_CODE_POINT && Character.getName(cp) != null
                && Character.getName(cp).equals(fallback(cp));
            boolean same = in && start >= 0 && fallback(cp).startsWith(blockName(start) + " ");
            if (start >= 0 && !same) {
                ranges.append(hex(start)).append(' ').append(hex(cp - 1)).append(' ').append(blockName(start)).append('\n');
                start = -1;
            }
            if (in && start < 0) start = cp;
        }
        Files.write(Path.of(args[1]), ranges.toString().getBytes(StandardCharsets.US_ASCII));
        System.err.println(names.size() + " names, java " + System.getProperty("java.version"));
    }

    static String hex(int cp) {
        return Integer.toHexString(cp).toUpperCase();
    }

    static String blockName(int cp) {
        return Character.UnicodeBlock.of(cp).toString().replace('_', ' ');
    }

    static String fallback(int cp) {
        Character.UnicodeBlock b = Character.UnicodeBlock.of(cp);
        return b == null ? null : blockName(cp) + " " + hex(cp);
    }
}
