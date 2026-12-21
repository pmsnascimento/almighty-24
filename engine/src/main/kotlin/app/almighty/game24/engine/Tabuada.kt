// Times-table questions for the practice mode.
package app.almighty.game24.engine

/** One times-table question with its right [answer] and the three [options] to pick from. */
class Question(val text: String, val answer: Int, val options: List<Int>) {
    /** True when [choice] is the right answer. */
    fun isCorrect(choice: Int) = choice == answer
}

/**
 * Times-table questions. Level 1 is the easy tables, level 6 is the whole
 * table up to 12 with reverse and division questions. Always three options.
 */
class Tabuada(seed: Long) {
    private val rnd = Rng(seed)

    /** A new question for [level] 1 to 6. The same seed gives the same questions. */
    fun question(level: Int): Question {
        val l = level.coerceIn(1, 6)
        val tables = when (l) {
            1 -> listOf(2, 5, 10)
            2 -> listOf(1, 2, 3, 4, 5, 10)
            3 -> (1..10).toList()
            else -> (1..12).toList()
        }
        val b = tables[rnd.nextInt(tables.size)]
        val a = rnd.nextInt(1, if (l <= 2) 6 else if (l <= 3) 11 else 13)
        val product = a * b
        val kind = when (l) {
            in 1..3 -> 0
            4 -> rnd.nextInt(2)
            5 -> 2
            else -> rnd.nextInt(3)
        }
        return when (kind) {
            0 -> make("$a × $b = ?", product, listOf(product + b, product - b, (a + 1) * b, product + a, product + 1, product - 1, product + 2))
            1 -> make("? × $b = $product", a, listOf(a + 1, a - 1, a + 2, a - 2, b, a * 2))
            else -> make("$product ÷ $b = ?", a, listOf(a + 1, a - 1, a + 2, a - 2, b, product - b))
        }
    }

    /** The one question that unlocks the help: table 2 to 9, answer picked from three options. */
    fun helpQuestion(): Question {
        val b = rnd.nextInt(2, 10)
        val a = rnd.nextInt(1, 11)
        val product = a * b
        return make("$a × $b = ?", product, listOf(product + b, product - b, (a + 1) * b, (a - 1) * b, product + a, product + 1, product - 1))
    }

    /** Builds a question with the right answer and two wrong ones taken from [distractors], in random order. */
    private fun make(text: String, answer: Int, distractors: List<Int>): Question {
        val pool = rnd.shuffled(distractors.filter { it > 0 && it != answer }.distinct()).toMutableList()
        var extra = 1
        while (pool.size < 2) {
            if (answer + extra > 0 && answer + extra !in pool) pool += answer + extra
            extra++
        }
        val options = rnd.shuffled(listOf(answer) + pool.take(2))
        return Question(text, answer, options)
    }
}
