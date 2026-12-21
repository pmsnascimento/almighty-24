// Exact fractions, so the solver never makes rounding mistakes.
package app.almighty.game24.engine

/** Exact fraction. Always reduced, denominator always positive. */
class Frac private constructor(val num: Long, val den: Long) : Comparable<Frac> {
    val isInt: Boolean get() = den == 1L
    val isNegative: Boolean get() = num < 0

    operator fun plus(o: Frac) = of(num * o.den + o.num * den, den * o.den)
    operator fun minus(o: Frac) = of(num * o.den - o.num * den, den * o.den)
    operator fun times(o: Frac) = of(num * o.num, den * o.den)

    /** Returns null when dividing by zero. */
    operator fun div(o: Frac): Frac? = if (o.num == 0L) null else of(num * o.den, den * o.num)

    /** Orders fractions by value (cross multiplication, no rounding). */
    override fun compareTo(other: Frac): Int = (num * other.den).compareTo(other.num * den)
    /** Two fractions are equal when numerator and denominator match (they are always reduced). */
    override fun equals(other: Any?) = other is Frac && num == other.num && den == other.den
    /** Hash that matches [equals]. */
    override fun hashCode() = 31 * num.hashCode() + den.hashCode()
    /** Shows "3" for whole numbers and "3/4" for fractions. */
    override fun toString() = if (den == 1L) "$num" else "$num/$den"

    companion object {
        val ZERO = Frac(0, 1)
        /** Makes a reduced fraction. The denominator must not be zero. */
        fun of(n: Long, d: Long = 1): Frac {
            require(d != 0L) { "zero denominator" }
            val g = gcd(Math.abs(n), Math.abs(d)).let { if (it == 0L) 1L else it }
            val s = if (d < 0) -1 else 1
            return Frac(s * n / g, s * d / g)
        }

        /** Makes a whole number as a fraction. */
        fun of(n: Int) = of(n.toLong(), 1)

        private tailrec fun gcd(a: Long, b: Long): Long = if (b == 0L) a else gcd(b, a % b)
    }
}
