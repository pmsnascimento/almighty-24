package app.almighty.game24.engine

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

class FracTest {
    @Test fun reducesAndKeepsSign() {
        assertEquals(Frac.of(1, 2), Frac.of(2, 4))
        assertEquals(Frac.of(-1, 2), Frac.of(1, -2))
        assertEquals("8/3", Frac.of(16, 6).toString())
    }

    @Test fun arithmeticIsExact() {
        assertEquals(Frac.of(1), Frac.of(1, 3) + Frac.of(2, 3))
        assertEquals(Frac.of(8), Frac.of(8, 3) * Frac.of(3))
        assertEquals(Frac.of(3, 8), Frac.of(1, 2) / Frac.of(4, 3))
    }

    @Test fun divisionByZeroIsNull() = assertNull(Frac.of(5) / Frac.ZERO)
}

class SolverTest {
    private fun count(max: Int): Pair<Int, Int> {
        var total = 0; var ok = 0
        for (a in 1..max) for (b in a..max) for (c in b..max) for (d in c..max) {
            total++
            if (Solver.solutions(intArrayOf(a, b, c, d)).isNotEmpty()) ok++
        }
        return total to ok
    }

    @Test fun knownCountsMatchTheFullSearch() {
        assertEquals(495 to 404, count(9))
        assertEquals(1820 to 1362, count(13))
    }

    @Test fun fractionOnlyPuzzleIsSolved() {
        val s = Solver.solutions(intArrayOf(3, 3, 8, 8))
        assertTrue(s.isNotEmpty())
        assertTrue(s.all { it.value == Solver.TARGET })
        assertTrue(s.any { e -> e.nodes().any { !it.value.isInt } })
    }

    @Test fun unsolvableSetHasNoSolution() = assertTrue(Solver.solutions(intArrayOf(1, 1, 1, 1)).isEmpty())

    @Test fun equivalentSumsAreOneSolution() {
        assertEquals(1, Solver.solutions(intArrayOf(6, 6, 6, 6)).count { e -> e.nodes().all { it.op == Op.ADD } })
    }
}

class DifficultyTest {
    @Test fun exactlySixteenSetsNeedFractions() {
        var n = 0
        for (a in 1..13) for (b in a..13) for (c in b..13) for (d in c..13) {
            val r = Difficulty.of(intArrayOf(a, b, c, d)) ?: continue
            if (r.easiest.nodes().any { !it.value.isInt }) n++
        }
        assertEquals(16, n)
    }

    @Test fun additionIsEasierThanDivisionIsEasierThanFractions() {
        val add = Difficulty.of(intArrayOf(6, 6, 6, 6))!!.score
        val div = Difficulty.of(intArrayOf(9, 11, 12, 13))!!.score
        val frac = Difficulty.of(intArrayOf(3, 3, 8, 8))!!.score
        assertTrue(add < div, "add $add div $div")
        assertTrue(div < frac, "div $div frac $frac")
    }
}

class GeneratorTest {
    @Test fun everyTierGivesSolvablePuzzlesInsideItsRules() {
        for (t in Tier.ALL_TIERS) {
            val g = Generator(1000L + t.id)
            repeat(150) {
                val p = g.next(t.id)
                assertEquals(4, p.cards.size)
                assertTrue(p.cards.all { it in t.minCard..t.maxCard }, "tier ${t.id} ${p.cards}")
                assertFalse(p.cards.contains(24))
                val sols = Solver.solutions(p.cards.toIntArray())
                assertTrue(sols.isNotEmpty(), "tier ${t.id} ${p.cards} unsolvable")
                assertTrue(p.score in t.scoreMin..t.scoreMax, "tier ${t.id} score ${p.score} ${p.cards}")
                assertTrue(p.solutionCount >= t.minSolutions)
            }
        }
    }

    @Test fun sameSeedSamePuzzles() {
        val a = Generator(7).let { g -> List(30) { g.next(3).cards } }
        val b = Generator(7).let { g -> List(30) { g.next(3).cards } }
        assertEquals(a, b)
    }

    @Test fun tiersGetHarder() {
        val means = Tier.ALL_TIERS.map { t ->
            val g = Generator(55L + t.id)
            List(120) { g.next(t.id).score }.average()
        }
        for (i in 1 until means.size) assertTrue(means[i] > means[i - 1], "means $means")
    }

    @Test fun lastTiersNeedFractions() {
        for (id in listOf(9, 10)) {
            val g = Generator(3)
            repeat(40) { assertTrue(g.next(id).easiest.nodes().any { !it.value.isInt }) }
        }
    }

    @Test fun middleTiersNeedNoFractions() {
        for (id in 1..8) {
            val g = Generator(4L + id)
            repeat(40) { assertTrue(g.next(id).easiest.nodes().all { it.value.isInt }, "tier $id") }
        }
    }

    @Test fun rareTiersDoNotRepeatTooSoon() {
        val g = Generator(9)
        val seen = List(12) { g.next(10).cards.sorted() }
        assertEquals(seen.size, seen.toSet().size)
    }

    @Test fun tierOneNeedsOnlyPlusAndMinusToSolve() {
        val g = Generator(5)
        repeat(80) {
            val p = g.next(1)
            val easiest = Solver.solutions(p.cards.toIntArray()).minBy { Difficulty.cost(it) }
            assertTrue(easiest.nodes().all { it.op == Op.ADD || it.op == Op.SUB }, "${p.cards} $easiest")
        }
    }

    @Test fun generationIsFast() {
        val g = Generator(11)
        Tier.ALL_TIERS.forEach { g.next(it.id) }
        val t0 = System.nanoTime()
        repeat(200) { g.next(1 + it % Tier.COUNT) }
        assertTrue((System.nanoTime() - t0) / 1e6 / 200 < 80.0)
    }
}

class GameTest {
    @Test fun resultLandsOnSecondCard() {
        val g = Game(listOf(3, 6, 7, 9))
        assertTrue(g.apply(0, 1, Op.MUL))
        assertEquals(null, g.cards[0])
        assertEquals(Frac.of(18), g.cards[1]!!.value)
        assertEquals(3, g.remaining)
    }

    @Test fun invalidMovesChangeNothing() {
        val g = Game(listOf(3, 0 + 6, 7, 9))
        assertFalse(g.apply(0, 0, Op.ADD))
        assertTrue(g.apply(0, 1, Op.ADD))
        assertFalse(g.apply(0, 2, Op.ADD)) // slot 0 is empty now
        assertEquals(1, g.moves)
    }

    @Test fun divisionByZeroIsRefused() {
        val g = Game(listOf(5, 5, 2, 7))
        assertTrue(g.apply(0, 1, Op.SUB)) // 0 on slot 1
        assertFalse(g.apply(2, 1, Op.DIV))
    }

    @Test fun undoAndRestart() {
        val g = Game(listOf(3, 6, 7, 9))
        g.apply(0, 1, Op.ADD); g.apply(1, 2, Op.ADD)
        assertTrue(g.undo()); assertEquals(3, g.remaining) // one move left
        g.restart()
        assertEquals(4, g.remaining); assertFalse(g.canUndo)
    }

    @Test fun playingTheSolutionWins() {
        val g = Game(listOf(3, 6, 7, 9)) // (7 - 3) x 6 ... check with the solver
        val sol = Solver.solutions(intArrayOf(3, 6, 7, 9)).first()
        repeat(3) {
            val h = Hints.next(g, 3) as Hint.Step
            assertTrue(g.apply(h.a, h.b, h.op))
        }
        assertTrue(g.finished)
        assertTrue(g.won, "expr ${g.expression()} from ${sol}")
    }
}

class HintsTest {
    @Test fun levelsGoDeeper() {
        val g = Game(listOf(3, 6, 7, 9))
        assertTrue(Hints.next(g, 1) is Hint.Family)
        assertTrue(Hints.next(g, 2) is Hint.Pair)
        val step = Hints.next(g, 3) as Hint.Step
        assertTrue(g.apply(step.a, step.b, step.op))
    }

    @Test fun hintAfterABadMoveSaysUndo() {
        val g = Game(listOf(1, 1, 1, 1)) // unsolvable from the start
        assertEquals(Hint.Undo, Hints.next(g, 1))
    }

    @Test fun followingHintsKeepsEveryGeneratedPuzzleSolvableToTheEnd() {
        val gen = Generator(99)
        for (t in 1..Tier.COUNT) repeat(25) {
            val g = Game(gen.next(t).cards)
            repeat(3) {
                val h = Hints.next(g, 3) as Hint.Step
                assertTrue(g.apply(h.a, h.b, h.op))
            }
            assertTrue(g.won, "tier $t")
        }
    }

    @Test fun hintReSolvesAfterThePlayersOwnMove() {
        val g = Game(listOf(4, 4, 6, 6))
        g.apply(0, 1, Op.ADD) // player's own choice: 8, 6, 6
        val h = Hints.next(g, 3)
        assertTrue(h is Hint.Step || h is Hint.Undo)
        if (h is Hint.Step) assertTrue(g.apply(h.a, h.b, h.op))
    }
}

class TabuadaTest {
    @Test fun optionsAreThreeDistinctAndContainTheAnswer() {
        val t = Tabuada(1)
        for (level in 1..6) repeat(500) {
            val q = t.question(level)
            assertEquals(3, q.options.size)
            assertEquals(3, q.options.toSet().size, q.text)
            assertTrue(q.answer in q.options)
            assertTrue(q.options.all { it > 0 })
        }
    }

    @Test fun answersAreMathematicallyRight() {
        val t = Tabuada(2)
        for (level in 1..6) repeat(500) {
            val q = t.question(level)
            val parts = q.text.split(" ")
            when {
                q.text.startsWith("?") -> assertEquals(parts[4].toInt(), q.answer * parts[2].toInt())
                parts[1] == "×" -> assertEquals(parts[0].toInt() * parts[2].toInt(), q.answer)
                else -> assertEquals(parts[0].toInt(), q.answer * parts[2].toInt())
            }
        }
    }

    @Test fun easyLevelOnlyUsesEasyTables() {
        val t = Tabuada(3)
        repeat(200) {
            val q = t.question(1)
            val b = q.text.split(" ")[2].toInt()
            assertTrue(b in listOf(2, 5, 10))
        }
    }

    @Test fun helpQuestionsUseTables2To9WithThreeOptions() {
        val t = Tabuada(4)
        repeat(1000) {
            val q = t.helpQuestion()
            val parts = q.text.split(" ")
            assertTrue(parts[2].toInt() in 2..9, q.text)
            assertEquals(parts[0].toInt() * parts[2].toInt(), q.answer)
            assertEquals(3, q.options.toSet().size)
            assertTrue(q.answer in q.options)
        }
    }
}

class PhrasesTest {
    @Test fun thousandsOfMessages() {
        for (lang in listOf("pt", "en")) {
            val ph = Phrases(lang)
            assertTrue(ph.total() >= 100_000, "$lang ${ph.total()}")
            for (c in Cat.entries) repeat(50) { assertTrue(ph.say(c, "x").isNotBlank()) }
        }
    }

    @Test fun helpMessageNamesTheOperation() {
        for (lang in listOf("pt", "en")) repeat(20) { assertTrue("multiplicação" in Phrases(lang).say(Cat.Help, "multiplicação")) }
    }

    @Test fun noPlayerGenderAndNoBrazilianWords() {
        val bad = listOf("você", "vocês", "legal", "cara,", "ótimo", "bora", "bacana", "fazendo", "gente")
        val all = Phrases.PT.values.flatMap { p -> List(p.size) { p.at(it) } }
        for (s in all.filterIndexed { i, _ -> i % 7 == 0 }) bad.forEach { assertTrue(it !in s.lowercase(), s) }
    }

    @Test fun lastMessagesAreNotRepeated() {
        val ph = Phrases("pt", kotlin.random.Random(1))
        val got = List(12) { ph.say(Cat.Good) }
        assertEquals(got.size, got.toSet().size)
    }
}

class UpdatesTest {
    private val json = """{"tag_name":"v0.9.7","assets":[{"browser_download_url":"https://github.com/pmsnascimento/almighty-24/releases/download/v0.9.7/Almighty24-0.9.7.apk"},{"browser_download_url":"https://github.com/pmsnascimento/almighty-24/releases/download/v0.9.7/Almighty24-0.9.7-windows.exe"},{"browser_download_url":"https://github.com/pmsnascimento/almighty-24/releases/download/v0.9.7/SHA256SUMS.txt"}]}"""

    @Test fun comparesVersions() {
        assertTrue(Updates.isNewer("0.9.5", "v0.9.6"))
        assertTrue(Updates.isNewer("0.9.9", "0.10.0"))
        assertTrue(!Updates.isNewer("0.9.6", "0.9.6"))
        assertTrue(!Updates.isNewer("0.9.6", "0.9.5"))
        assertTrue(!Updates.isNewer("0.9.6", "junk"))
    }

    @Test fun picksTheFileForThePlatform() {
        assertEquals("0.9.7", Updates.parse(json, "0.9.6", ".apk")?.version)
        assertTrue(Updates.parse(json, "0.9.6", ".apk")!!.url.endsWith("Almighty24-0.9.7.apk"))
        assertTrue(Updates.parse(json, "0.9.6", "-windows.exe")!!.url.endsWith("windows.exe"))
        assertTrue(Updates.parse(json, "0.9.7", ".apk") == null)
    }

    @Test fun refusesLinksOutsideTheRepository() {
        val evil = json.replace("pmsnascimento/almighty-24", "someone/else")
        assertEquals(Updates.PAGE, Updates.parse(evil, "0.9.6", ".apk")!!.url)
    }
}

class ChirpsTest {
    private fun hash(a: ShortArray) = a.fold(7L) { h, s -> h * 31 + s }

    @Test fun sameSeedSameSound() {
        for (k in Chirps.Kind.entries) assertEquals(hash(Chirps.render(k, 5)), hash(Chirps.render(k, 5)))
    }

    @Test fun everySeedSoundsDifferent() {
        for (k in Chirps.Kind.entries) {
            val hashes = (1L..600L).map { hash(Chirps.render(k, it)) }.toSet()
            assertTrue(hashes.size >= 598, "$k ${hashes.size}")
        }
    }

    @Test fun soundsAreAudibleShortAndNotClipped() {
        for (k in Chirps.Kind.entries) for (seed in 1L..40L) {
            val s = Chirps.render(k, seed)
            val sec = s.size.toDouble() / Chirps.RATE
            assertTrue(sec in 0.05..4.0, "$k $seed $sec")
            val peak = s.maxOf { kotlin.math.abs(it.toInt()) }
            assertTrue(peak in 5000..32767, "$k $seed peak $peak")
            // Starts and ends quietly, so there are no clicks.
            assertTrue(kotlin.math.abs(s.first().toInt()) < 1500 && kotlin.math.abs(s.last().toInt()) < 1500, "$k $seed edges")
        }
    }

    @Test fun sameLengthsAsTheWindowsApp() {
        val want = mapOf(
            Chirps.Kind.Piu to listOf(9211, 5115, 5773), Chirps.Kind.Tweet to listOf(11563, 13512, 9969), Chirps.Kind.Trill to listOf(9399, 15551, 8030),
            Chirps.Kind.Happy to listOf(15464, 17694, 14747), Chirps.Kind.Win to listOf(60899, 57021, 67119), Chirps.Kind.Soft to listOf(4565, 4820, 3364),
            Chirps.Kind.Peep to listOf(1661, 1910, 1669), Chirps.Kind.Whistle to listOf(31329, 34106, 42442), Chirps.Kind.Call to listOf(34834, 19558, 38378),
            Chirps.Kind.Warble to listOf(45531, 35768, 37206), Chirps.Kind.Cheer to listOf(15400, 12706, 17632), Chirps.Kind.Pet to listOf(11406, 7743, 12083),
            Chirps.Kind.Crack to listOf(5911, 3949, 5588), Chirps.Kind.Rustle to listOf(6111, 6017, 4317),
        )
        assertEquals(Chirps.Kind.entries.size, want.size)
        for ((k, lens) in want) assertEquals(lens, (1L..3L).map { Chirps.render(k, it).size }, "$k")
    }

    @Test fun wavHasAHeader() {
        val w = Chirps.wav(Chirps.render(Chirps.Kind.Piu, 1))
        assertEquals("RIFF", String(w, 0, 4)); assertEquals("WAVE", String(w, 8, 4))
    }

    @Test fun boyTextsUseMasculineWordsAndALowerVoice() {
        assertEquals("Estou orgulhoso!", Phrases.masculine("Estou orgulhosa!"))
        assertEquals("Pronto para brincar!", Phrases.masculine("Pronta para brincar!"))
        assertEquals("Fico todo contente.", Phrases.masculine("Fico toda contente."))
        assertEquals("Até o caturro volta atrás.", Phrases.masculine("Até a caturra volta atrás."))
        assertEquals("Boa jogada!", Phrases.masculine("Boa jogada!"))
        val a = Chirps.render(Chirps.Kind.Tweet, 5); val b = Chirps.render(Chirps.Kind.Tweet, 5, true)
        assertEquals(a.size, b.size)
        fun cross(x: ShortArray) = (1 until x.size).count { (x[it - 1] < 0) != (x[it] < 0) }
        assertTrue(cross(b) < cross(a))
        assertTrue(a.contentEquals(Chirps.render(Chirps.Kind.Tweet, 5, false)))
    }

    @Test fun hapticFollowsTheSoundLikeTheWindowsApp() {
        // Same numbers as the Rust test: (steps, sum of strengths).
        val want = listOf(Triple(Chirps.Kind.Win, 1L, 139 to 20497), Triple(Chirps.Kind.Crack, 2L, 9 to 742), Triple(Chirps.Kind.Cheer, 3L, 40 to 5702),
            Triple(Chirps.Kind.Rustle, 4L, 15 to 702), Triple(Chirps.Kind.Pet, 5L, 21 to 1514))
        for ((k, seed, w) in want) {
            val h = Chirps.haptic(Chirps.render(k, seed), k)
            assertEquals(w, h.size to h.sum(), "$k")
        }
        assertEquals(0, Chirps.haptic(Chirps.render(Chirps.Kind.Peep, 1), Chirps.Kind.Peep).size, "a peep does not buzz")
    }

    @Test fun buzzLevelsMatchTheWindowsApp() {
        assertEquals(listOf(0, 1035, 1719, 2295), (0..3).map { Chirps.buzzScaled(Chirps.BUZZ_TRIPLE, it).sum() })
        assertEquals(listOf(104, 104), Chirps.buzzScaled(Chirps.BUZZ_TICK, 1).toList())
        assertEquals(listOf(30, 0), Chirps.buzzScaled(intArrayOf(10, 0), 1).toList())
        assertEquals(9, Chirps.BUZZ_FINISH.size)
    }

    /** Every category has the same number of parts, in both languages, so no moment of the game runs out of lines first. */
    @Test fun everyCategoryHasAtLeast143Parts() {
        for ((name, map) in listOf("pt" to Phrases.PT, "en" to Phrases.EN)) {
            for (c in Cat.entries) {
                val p = map.getValue(c)
                assertTrue(p.openers.size + p.middles.size + p.closers.size >= 143, "$name $c has too few parts")
            }
        }
    }

    /** The release text is shown to the player before anything is downloaded, in his or her language. */
    @Test fun updateNotesAreReadFromTheRelease() {
        val json = """{"tag_name":"v9.9.9","body":"**Português**\r\n- Primeira \"novidade\".\r\n- Segunda.\r\n\r\n**English**\r\n- First news.","assets":[]}"""
        val info = Updates.parse(json, "1.0.0", ".apk")!!
        assertEquals(listOf("Primeira \"novidade\".", "Segunda."), Updates.notesFor(info, true))
        assertEquals(listOf("First news."), Updates.notesFor(info, false))
    }
}
