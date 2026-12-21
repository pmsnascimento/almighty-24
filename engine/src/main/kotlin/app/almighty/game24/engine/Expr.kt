// Calculation trees: the four operations and the expressions built from them.
package app.almighty.game24.engine

/** The four arithmetic operations. [commutative] is true when the order of the two sides does not matter. */
enum class Op(val symbol: Char, val commutative: Boolean) {
    ADD('+', true), SUB('-', false), MUL('×', true), DIV('÷', false);

    /** Applies the operation to [a] and [b]. Returns null when the result is not defined (division by zero). */
    fun apply(a: Frac, b: Frac): Frac? = when (this) {
        ADD -> a + b
        SUB -> a - b
        MUL -> a * b
        DIV -> a / b
    }
}

/** A calculation tree: a single number (leaf) or an operation on two smaller trees. */
sealed interface Expr {
    val value: Frac

    /** A plain card number. */
    data class Leaf(val n: Int) : Expr {
        override val value: Frac = Frac.of(n)
        // Shows the card number as text.
        override fun toString() = "$n"
    }

    /** An operation on two sub-expressions. Use [of] to build one, so the value is always checked. */
    class Bin private constructor(val op: Op, val left: Expr, val right: Expr, override val value: Frac) : Expr {
        // Shows the sum, product and so on with brackets only where they are needed.
        override fun toString(): String = "${wrap(left, false)} ${op.symbol} ${wrap(right, true)}"

        /** Adds brackets around a child when its operation would change the meaning without them. */
        private fun wrap(e: Expr, isRight: Boolean): String {
            if (e !is Bin) return e.toString()
            val needs = when (op) {
                Op.MUL, Op.DIV -> e.op == Op.ADD || e.op == Op.SUB || (isRight && (e.op == Op.MUL || e.op == Op.DIV))
                Op.SUB -> isRight && (e.op == Op.ADD || e.op == Op.SUB)
                Op.ADD -> false
            }
            return if (needs) "($e)" else e.toString()
        }

        companion object {
            /** Builds the operation, or returns null when it is not allowed (for example division by zero). */
            fun of(op: Op, l: Expr, r: Expr): Bin? {
                val v = op.apply(l.value, r.value) ?: return null
                return Bin(op, l, r, v)
            }
        }
    }

    /** Leaves in left-to-right order. */
    fun leaves(): List<Int> = when (this) {
        is Leaf -> listOf(n)
        is Bin -> left.leaves() + right.leaves()
    }

    /** Operation nodes, children first. */
    fun nodes(): List<Bin> = when (this) {
        is Leaf -> emptyList()
        is Bin -> left.nodes() + right.nodes() + this
    }

    /**
     * Canonical text used to count distinct solutions: sums and products are
     * flattened and sorted, so 6+6+6+6 written in any order is one solution.
     */
    fun canonical(): String = when (this) {
        is Leaf -> "$n"
        is Bin -> if (op.commutative) {
            val parts = ArrayList<String>()
            collect(op, parts)
            parts.sort()
            parts.joinToString(op.symbol.toString(), "(", ")")
        } else "(${left.canonical()}${op.symbol}${right.canonical()})"
    }

    /** Gathers the parts of a chain of the same operation, so the order of the parts can be ignored. */
    private fun collect(o: Op, out: MutableList<String>) {
        if (this is Bin && op == o) {
            left.collect(o, out); right.collect(o, out)
        } else out += canonical()
    }
}
