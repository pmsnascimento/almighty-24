// A small random generator that gives the same numbers on every platform.
package app.almighty.game24.engine

/**
 * Small seeded random generator (SplitMix64). The Android and the Windows app use the same
 * algorithm, so the same seed gives the same puzzle on both.
 */
class Rng(seed: Long) {
    private var state = seed

    /** The next 64 bit random number. */
    fun nextLong(): Long {
        state += -7046029254386353131L // 0x9E3779B97F4A7C15
        var z = state
        z = (z xor (z ushr 30)) * -4658895280553007687L // 0xBF58476D1CE4E5B9
        z = (z xor (z ushr 27)) * -7723592293110705685L // 0x94D049BB133111EB
        return z xor (z ushr 31)
    }

    /** A number from 0 until [until]. */
    fun nextInt(until: Int): Int = ((nextLong() ushr 1) % until).toInt()

    /** A number from [from] until [until]. */
    fun nextInt(from: Int, until: Int): Int = from + nextInt(until - from)

    /** A random true or false. */
    fun nextBoolean(): Boolean = (nextLong() ushr 63) == 1L

    /** Fisher-Yates from the end, same steps in every app. */
    fun <T> shuffled(list: List<T>): List<T> {
        val a = list.toMutableList()
        for (i in a.size - 1 downTo 1) {
            val j = nextInt(i + 1)
            val t = a[i]; a[i] = a[j]; a[j] = t
        }
        return a
    }
}
