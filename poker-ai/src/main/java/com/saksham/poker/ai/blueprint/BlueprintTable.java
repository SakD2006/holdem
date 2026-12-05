package com.saksham.poker.ai.blueprint;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;

/**
 * A trained strategy (`trainer holdem --save`): for each information set, the summed strategy of
 * training, whose proportions are the average strategy the blueprint plays.
 *
 * <p>Held as one open-addressing table of keys and one array of sums, rather than a map of objects:
 * a strategy has millions of information sets. Immutable and safe to share once built.
 */
public final class BlueprintTable {

    private final long[] keys;
    private final float[] sums;
    /** Strategy sums per information set, as the file has them. */
    private final int width;
    private final GameTree tree;
    private final int mask;
    private final int size;

    private BlueprintTable(long[] keys, float[] sums, int width, GameTree tree, int size) {
        this.keys = keys;
        this.sums = sums;
        this.width = width;
        this.tree = tree;
        this.mask = keys.length - 1;
        this.size = size;
    }

    /** The game tree the strategy was trained on. */
    public GameTree tree() {
        return tree;
    }

    /**
     * Reads a file written by {@code trainer holdem --save}: {@code HOLDEMB2} files name their tree and
     * the sums per entry; older {@code HOLDEMBP} files are the shallow tree with six.
     *
     * @throws IllegalArgumentException if the bytes are not such a file
     */
    public static BlueprintTable read(ByteBuffer bytes) {
        ByteBuffer in = bytes.duplicate().order(ByteOrder.LITTLE_ENDIAN);
        byte[] magic = new byte[8];
        in.get(magic);
        String kind = new String(magic, StandardCharsets.US_ASCII);
        GameTree tree;
        int width;
        if (kind.equals("HOLDEMB2")) {
            tree = GameTree.byId(in.getInt());
            width = in.getInt();
        } else if (kind.equals("HOLDEMBP")) {
            tree = GameTree.SHALLOW;
            width = 6;
        } else {
            throw new IllegalArgumentException("Not a blueprint file: it does not start with HOLDEMB2 or HOLDEMBP.");
        }
        if (width < 1 || width > 16) {
            throw new IllegalArgumentException("A blueprint file with " + width + " sums per entry.");
        }
        in.getLong(); // the writer's count, a hint only: the entries that follow are what count
        int entries = in.remaining() / (8 + 4 * width);
        // A power of two at most three-quarters full: about 130 MB for three million entries.
        int needed = Math.max(16, (int) Math.ceil(entries / 0.75));
        int capacity = Integer.highestOneBit(needed - 1) << 1;
        long[] keys = new long[capacity];
        float[] sums = new float[capacity * width];
        int size = 0;
        for (int e = 0; e < entries; e++) {
            long key = in.getLong();
            int slot = slotFor(keys, capacity - 1, key);
            if (keys[slot] == 0) {
                keys[slot] = key;
                size++;
            }
            for (int a = 0; a < width; a++) {
                sums[slot * width + a] = in.getFloat();
            }
        }
        return new BlueprintTable(keys, sums, width, tree, size);
    }

    /** The slot holding {@code key}, or the empty slot where it would go. */
    private static int slotFor(long[] keys, int mask, long key) {
        int i = (int) mix(key) & mask;
        while (keys[i] != 0 && keys[i] != key) {
            i = (i + 1) & mask;
        }
        return i;
    }

    private static long mix(long key) {
        long z = key + 0x9E37_79B9_7F4A_7C15L;
        z = (z ^ (z >>> 30)) * 0xBF58_476D_1CE4_E5B9L;
        z = (z ^ (z >>> 27)) * 0x94D0_49BB_1331_11EBL;
        return z ^ (z >>> 31);
    }

    /** The trainer stores key 0 as 1, since 0 marks an empty slot. */
    private static long stored(long key) {
        return key == 0 ? 1 : key;
    }

    /** Information sets in the table. */
    public int size() {
        return size;
    }

    /** Whether training ever reached this information set. */
    public boolean contains(long key) {
        return keys[slotFor(keys, mask, stored(key))] != 0;
    }

    /**
     * The average strategy at {@code key} over {@code actions} legal actions, or {@code null} if
     * the table has no entry for it.
     */
    public double[] probabilities(long key, int actions) {
        int slot = slotFor(keys, mask, stored(key));
        if (keys[slot] == 0) {
            return null;
        }
        double[] out = new double[actions];
        double total = 0;
        for (int a = 0; a < actions && a < width; a++) {
            out[a] = Math.max(0, sums[slot * width + a]);
            total += out[a];
        }
        for (int a = 0; a < actions; a++) {
            out[a] = total > 0 ? out[a] / total : 1.0 / actions;
        }
        return out;
    }

    /**
     * What the blueprint plays at {@code key}: its average strategy, or, where it never trained,
     * check or call every time (as the trainer's own evaluation does).
     */
    public double[] strategyOrCall(long key, int[] legal) {
        double[] probs = probabilities(key, legal.length);
        if (probs != null) {
            return probs;
        }
        double[] call = new double[legal.length];
        for (int a = 0; a < legal.length; a++) {
            call[a] = legal[a] == AbstractHand.CALL ? 1 : 0;
        }
        return call;
    }
}
