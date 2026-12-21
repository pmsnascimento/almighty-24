package app.almighty.game24.engine

/** Prints test vectors (same seed, same result) that the Windows app must reproduce. */
fun main() {
    val gen = (1..10).flatMap { tier ->
        listOf(1L, 7L, tier * 100000L + 3).map { seed ->
            val g = Generator(seed)
            val ps = List(3) { g.next(tier) }
            """{"tier":$tier,"seed":$seed,"puzzles":[${ps.joinToString(",") { """{"cards":${it.cards},"score":${it.score},"solutions":${it.solutionCount},"easiest":"${it.easiest}"}""" }}]}"""
        }
    }
    val tab = listOf(1L, 42L, 99999L).map { seed ->
        val t = Tabuada(seed)
        val qs = List(3) { t.helpQuestion() } + List(3) { t.question(1 + it * 2) }
        """{"seed":$seed,"questions":[${qs.joinToString(",") { """{"text":"${it.text}","answer":${it.answer},"options":${it.options}}""" }}]}"""
    }
    println("""{"generator":[${gen.joinToString(",")}],"tabuada":[${tab.joinToString(",")}]}""")
}
