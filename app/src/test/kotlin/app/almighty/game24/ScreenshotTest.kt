package app.almighty.game24

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.ui.unit.dp
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.test.core.app.ApplicationProvider
import com.github.takahirom.roborazzi.captureRoboImage
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "pt-w411dp-h891dp-xxhdpi", sdk = [34])
class ScreenshotTest {
    @get:Rule val rule = createComposeRule()

    /** A day with no special season, so the pictures do not depend on the real date. */
    @Before fun plainDay() { Accessories.clock = { java.time.LocalDate.of(2026, 11, 20) } }
    @After fun realDay() { Accessories.clock = { java.time.LocalDate.now() } }

    private fun progress() = Progress(ApplicationProvider.getApplicationContext<android.content.Context>().filesDir).also { it.reset() }
    private fun shot(name: String) = rule.onRoot().captureRoboImage("build/shots/$name.png")

    @Composable
    private fun Frame(colors: Colors, content: @Composable () -> Unit) {
        CompositionLocalProvider(LocalColors provides colors, LocalTexts provides Texts("pt"), LocalVersion provides "1.0.16") { Box(Modifier.fillMaxSize().background(colors.bg)) { content() } }
    }

    private fun play(colors: Colors, p: Progress = progress()) {
        rule.setContent { Frame(colors) { PlayScreen(p, Screen.Play(1, 1, 100001L), {}, {}) } }
        rule.waitForIdle(); Thread.sleep(1500); rule.waitForIdle()
    }

    private fun tap(vararg d: String) = d.forEach { rule.onNodeWithContentDescription(it).performClick(); rule.waitForIdle() }

    @Test fun homeLight() { val p = progress(); rule.setContent { Frame(LightColors) { HomeScreen(p, null, {}) {} } }; shot("home-light") }
    @Test fun homeUpdate() { val p = progress(); rule.setContent { Frame(LightColors) { HomeScreen(p, app.almighty.game24.engine.Updates.Info("1.0.17", "https://github.com/x", null), {}) {} } }; shot("home-update") }
    @Test fun homeDark() { val p = progress(); rule.setContent { Frame(DarkColors) { HomeScreen(p, null, {}) {} } }; shot("home-dark") }

    @Test fun worldsAmoled() {
        val p = progress(); p.finishLevel(1, 1, 3); p.finishLevel(1, 2, 2)
        rule.setContent { Frame(AmoledColors) { WorldsScreen(p, {}, {}) } }
        shot("worlds-amoled")
    }

    @Test fun playLight() { play(LightColors); shot("play-light") }
    @Test fun playDark() { play(DarkColors); shot("play-dark") }
    @Test fun playAmoled() { play(AmoledColors); shot("play-amoled") }

    @Test fun goodMove() { play(LightColors); tap("9", "+", "7"); shot("play-good") }
    @Test fun curiousMove() { play(LightColors); tap("9", "×", "7"); shot("play-curious") }

    @Test fun win() {
        play(LightColors); tap("4", "−", "12", "9", "+", "7", "16", "−", "-8")
        rule.onNode(isDialog()).captureRoboImage("build/shots/win.png")
    }

    @Test fun solutionsOn() {
        val p = progress(); p.setShowSolutions(true)
        play(DarkColors, p); shot("play-solutions")
        p.setShowSolutions(false)
    }

    @Test fun parentsAmoled() {
        val p = progress()
        rule.setContent { Frame(AmoledColors) { ParentsScreen(p, {}, {}) } }
        shot("parents-gate")
    }

    @Test fun worldsEggs() {
        val p = progress(); for (l in 1..6) p.finishLevel(1, l, 3); p.claimEgg(1, 6)
        for (l in 7..9) p.finishLevel(1, l, if (l % 2 == 0) 3 else 2)
        rule.setContent { Frame(LightColors) { WorldsScreen(p, {}, {}) } }
        shot("worlds-eggs")
    }

    @Test fun eggGames() {
        val p = progress(); for (l in 1..3) p.finishLevel(1, l, if (l == 2) 2 else 3)
        rule.setContent { Frame(LightColors) { EggScreen(p, Screen.Egg(1, 0), {}, {}) } }
        shot("egg-games")
    }

    @Test fun collection() {
        val p = progress(); for (l in 1..6) p.finishLevel(1, l, 3); val got = p.claimEgg(1, 6)!!
        for (t in 3..9) for (l in 1..Worlds.of(t).games) { p.finishLevel(t, l, 3); p.claimEgg(t, l) }
        p.select(got.id)
        rule.setContent { Frame(DarkColors) { CollectionScreen(p, {}, {}) } }
        shot("collection-dark")
    }

    @Test fun hatch() {
        rule.mainClock.autoAdvance = false
        rule.setContent { Frame(LightColors) { androidx.compose.foundation.layout.Column { HatchedPose(Skins.byId("ouro"), 3) } } }
        rule.mainClock.advanceTimeBy(2200)
        shot("hatch-gold")
    }

    @Test fun tabuadaGame() {
        val p = progress()
        rule.setContent { Frame(LightColors) { TabuadaScreen(p, {}) } }
        rule.waitForIdle(); Thread.sleep(300); rule.waitForIdle()
        shot("tabuada-game")
    }

    @Test fun parties() {
        rule.setContent {
            Frame(LightColors) {
                androidx.compose.foundation.layout.Column(Modifier.size(411.dp, 800.dp)) {
                    (0 until CELEBRATIONS step 6).toList().chunked(2).forEach { row ->
                        androidx.compose.foundation.layout.Row {
                            for (v in row) Box(Modifier.size(205.dp, 200.dp)) { Celebration(v, Modifier.fillMaxSize()); Mascot(90.dp, Mood.Cheer, lively = false, modifier = Modifier.align(androidx.compose.ui.Alignment.Center)) }
                        }
                    }
                }
            }
        }
        shot("parties")
    }

    @Test fun mascotActs() {
        rule.setContent {
            Frame(LightColors) {
                androidx.compose.foundation.layout.Column(Modifier.size(411.dp, 800.dp)) {
                    Act.entries.chunked(3).forEach { row ->
                        androidx.compose.foundation.layout.Row {
                            for (a in row) Mascot(130.dp, if (a == Act.Think) Mood.Curious else Mood.Idle, fixedAct = a, lively = false)
                        }
                    }
                }
            }
        }
        shot("mascot-acts")
    }

    @Test fun settings() {
        val p = progress()
        rule.setContent { Frame(LightColors) { SettingsScreen(p, "1.0.16", {}, {}, {}, {}) } }
        shot("settings")
    }

    @Test fun fullEggStaysClosedUntilOpened() {
        val p = progress()
        for (l in 1..6) p.finishLevel(1, l, 3)
        // Full, but nobody opened it yet: it waits, closed, and the cockatiel is not owned.
        kotlin.test.assertTrue(p.eggPending(1, 0))
        kotlin.test.assertNotNull(p.pendingEgg(1, 6))
        kotlin.test.assertTrue(!p.eggHatched(1, 0) && !p.owns("cinzenta"))
        // A pending egg can be opened later from the levels list.
        kotlin.test.assertNotNull(p.hatchEgg(1, 0))
        kotlin.test.assertTrue(p.eggHatched(1, 0) && p.owns("cinzenta") && !p.eggPending(1, 0))
        kotlin.test.assertNull(p.hatchEgg(1, 0))
        // A present that was won and not opened waits in the list until it is opened.
        val id = Accessories.all.first().id
        p.addPendingGift(id)
        kotlin.test.assertTrue(p.hasPendingGift(id) && !p.ownsAcc(id))
        p.giveAcc(id)
        kotlin.test.assertTrue(!p.hasPendingGift(id) && p.ownsAcc(id))
    }

    @Test fun rewardRules() {
        val p = progress()
        for (l in 1..6) p.finishLevel(1, l, 2) // all games played, but only 2 seeds each
        kotlin.test.assertNull(p.claimEgg(1, 6))
        kotlin.test.assertTrue(!p.eggFull(1, 0))
        for (l in 1..5) p.finishLevel(1, l, 3)
        kotlin.test.assertNull(p.claimEgg(1, 5)) // the sixth game is still short
        p.finishLevel(1, 6, 3)
        val s = p.claimEgg(1, 6)
        kotlin.test.assertNotNull(s)
        kotlin.test.assertEquals("cinzenta", s.id)
        kotlin.test.assertNull(p.claimEgg(1, 6))
        kotlin.test.assertTrue(!p.worldOpen(2)) // the last egg of world 1 is not at 90%
        // Egg 2 of world 1: 90% opens the next egg, but only 100% hatches the cockatiel.
        kotlin.test.assertTrue(!p.eggOpen(1, 2))
        for (l in 7..12) p.finishLevel(1, l, 3)
        for (l in 13..17) p.finishLevel(1, l, 3)
        p.finishLevel(1, 18, 2)
        kotlin.test.assertTrue(p.eggPercent(1, 2) >= 90 && !p.eggFull(1, 2))
        kotlin.test.assertNull(p.claimEgg(1, 18))
        kotlin.test.assertTrue(p.worldOpen(2))
        p.finishLevel(1, 18, 3); p.claimEgg(1, 18)
        kotlin.test.assertTrue(p.worldDone(1))
        kotlin.test.assertTrue(p.worldOpen(2))
        for (t in 7..10) for (l in 1..Worlds.of(t).games) { p.finishLevel(t, l, 3) }
        val metals = (7..10).map { t -> p.claimEgg(t, 1)!!.id }
        kotlin.test.assertEquals(listOf("bronze", "prata", "ouro", "platina"), metals)
        p.select("ouro")
        kotlin.test.assertEquals("ouro", p.selectedSkin)
        kotlin.test.assertEquals("ouro", Progress(ApplicationProvider.getApplicationContext<android.content.Context>().filesDir).selectedSkin)
        p.select("albina") // not owned, ignored
        kotlin.test.assertEquals("ouro", p.selectedSkin)
    }

    @Test fun languageIsSaved() {
        val p = progress(); p.setLanguage(2)
        kotlin.test.assertEquals(2, Progress(ApplicationProvider.getApplicationContext<android.content.Context>().filesDir).language)
        p.setLanguage(0)
    }

    @Test fun launcherIcon() {
        rule.setContent {
            Box(Modifier.size(432.dp)) {
                androidx.compose.foundation.Image(androidx.compose.ui.res.painterResource(R.drawable.ic_launcher_background), null, Modifier.fillMaxSize())
                androidx.compose.foundation.Image(androidx.compose.ui.res.painterResource(R.drawable.ic_launcher_foreground), null, Modifier.fillMaxSize())
            }
        }
        shot("launcher-icon")
    }

    @Test fun wardrobeAllPlaces() {
        val p = progress()
        for (id in Accessories.ids()) p.giveAcc(id)
        for (id in listOf(9, 23, 30, 38)) p.putOn(Skins.DEFAULT, id)
        rule.setContent { Frame(LightColors) { WardrobeScreen(p, onBack = {}) } }
        shot("wardrobe-0")
    }

    @Test fun wardrobeGridsAndGift() {
        rule.setContent {
            Frame(LightColors) {
                androidx.compose.foundation.layout.Column(Modifier.size(411.dp, 760.dp)) {
                    Accessories.ids().chunked(8).forEach { row ->
                        androidx.compose.foundation.layout.Row { for (id in row) AccIcon(id, 50.dp) }
                    }
                    androidx.compose.foundation.layout.Row {
                        for ((t, k) in listOf(-1f to 0f, -1f to 0.6f, 0.2f to 1f, 0.6f to 1f, 1.5f to 1f)) {
                            androidx.compose.foundation.Canvas(Modifier.size(80.dp)) {
                                val s = size.width
                                if (t > 0f) { drawRays(s / 2f, s * 0.41f, s * 0.5f, 1f, 0.6f) }
                                drawGift(0f, 0f, s, 2, 0f, k, t, false)
                                if (t > 0f) { drawGiftConfetti(s / 2f, s * 0.3f, s, t); drawAccIcon(14, s * 0.2f, s * 0.1f, s * 0.6f) }
                            }
                        }
                    }
                }
            }
        }
        shot("gift-and-icons")
    }

    @Test fun dressedMascots() {
        rule.setContent {
            Frame(LightColors) {
                androidx.compose.foundation.layout.Column(Modifier.size(411.dp, 700.dp)) {
                    listOf(intArrayOf(9, 23, 30, 38), intArrayOf(11, 24, 32, 44), intArrayOf(14, 25, 34, 40), intArrayOf(20, 28, 35, 47), intArrayOf(15, 27, 31, 42), intArrayOf(12, 26, 36, 49)).chunked(3).forEach { row ->
                        androidx.compose.foundation.layout.Row { for (d in row) Mascot(130.dp, Mood.Idle, lively = false, dress = d) }
                    }
                }
            }
        }
        shot("dressed")
    }

    @Test fun mysteryEggs() {
        rule.setContent {
            Frame(LightColors) {
                androidx.compose.foundation.layout.Row { for (c in listOf(0f, 0.4f, 0.9f)) EggMystery(Modifier.size(120.dp, 150.dp), crack = c) }
            }
        }
        shot("mystery-eggs")
    }

    @Test fun accessoryProgress() {
        val p = progress()
        val sk = Skins.DEFAULT
        p.wear(sk, 3); kotlin.test.assertContentEquals(IntArray(4), p.outfit(sk), "cannot wear what is not owned")
        p.giveAcc(3); p.giveAcc(23)
        p.wear(sk, 3); kotlin.test.assertEquals(3, p.outfit(sk)[0])
        p.wear(sk, 23); kotlin.test.assertContentEquals(intArrayOf(3, 23, 0, 0), p.outfit(sk))
        p.wear(sk, 3); kotlin.test.assertEquals(0, p.outfit(sk)[0])
        p.putOn(sk, 3); kotlin.test.assertContentEquals(IntArray(4), p.outfit("other"))
        p.strip(sk); kotlin.test.assertContentEquals(IntArray(4), p.outfit(sk))
        p.setMale(true)
        kotlin.test.assertTrue(Accessories.count >= 186)
        for (s in Slot.entries) kotlin.test.assertTrue(Accessories.idsOf(s).size >= 8)
        kotlin.test.assertEquals(Accessories.count, Accessories.ids().max())
    }

    /** Seasons open a month before their date, hide their accessories outside it and wrap their presents. Same rules as the Windows tests. */
    @Test fun seasonsOpenAMonthBefore() {
        fun d(y: Int, m: Int, day: Int) = java.time.LocalDate.of(y, m, day)
        kotlin.test.assertEquals(d(2026, 4, 5), Seasons.easter(2026))
        kotlin.test.assertEquals(d(2027, 3, 28), Seasons.easter(2027))
        kotlin.test.assertEquals(d(2038, 4, 25), Seasons.easter(2038))
        fun on(y: Int, m: Int, day: Int) = Accessories.activeSeasons(d(y, m, day))
        kotlin.test.assertTrue("natal" in on(2026, 11, 25)); kotlin.test.assertFalse("natal" in on(2026, 11, 24))
        kotlin.test.assertTrue("natal" !in on(2027, 1, 3) && "reis" in on(2027, 1, 3))
        kotlin.test.assertTrue("halloween" in on(2026, 10, 20) && "halloween" !in on(2026, 11, 3))
        kotlin.test.assertTrue("carnaval" in on(2026, 2, 17) && "carnaval" in on(2026, 1, 20) && "carnaval" !in on(2026, 1, 10))
        kotlin.test.assertTrue("pascoa" in on(2026, 3, 10) && "pascoa" !in on(2026, 4, 20))
        kotlin.test.assertTrue(on(2026, 11, 20).isEmpty())
        kotlin.test.assertEquals("natal", Accessories.seasonOf(106))
        kotlin.test.assertFalse(106 in Accessories.visibleIds(d(2026, 11, 20))); kotlin.test.assertTrue(106 in Accessories.visibleIds(d(2026, 12, 10)))
        for (s in Slot.entries) kotlin.test.assertFalse(106 in Accessories.idsOf(s), "seasonal things are only in the special page")
        for (s in Accessories.seasons) kotlin.test.assertTrue(Accessories.idsOfSeason(s.name).isNotEmpty(), s.name)
        val rnd = kotlin.random.Random(7)
        repeat(200) { kotlin.test.assertNull(Accessories.seasonOf(Accessories.pickGift({ false }, rnd, d(2026, 11, 20))!!)) }
        val seasonal = (0 until 400).count { Accessories.seasonOf(Accessories.pickGift({ false }, rnd, d(2026, 12, 10))!!) != null }
        kotlin.test.assertTrue(seasonal > 100, "got $seasonal")
        kotlin.test.assertNull(Accessories.pickGift({ true }, rnd, d(2026, 12, 10)))
        kotlin.test.assertEquals(Accessories.seasonIndex("natal"), Wraps.season(Accessories.wrapFor(106, rnd)))
        kotlin.test.assertEquals(-1, Wraps.season(Accessories.wrapFor(1, rnd)))
        // Wraps are made on the spot: many different looks, all drawable.
        val looks = (0 until 300).map { Wraps.style(Wraps.code(rnd.nextInt(1 shl 22), -1)) }
        kotlin.test.assertTrue(looks.map { it.paper }.toSet().size > 200 && looks.map { it.pattern }.toSet() == setOf(0, 1, 2, 3, 4, 5))
    }

    /** Dozens of lines for every accessory, in both languages, with the right little word in Portuguese. Same checks as the Windows tests. */
    @Test fun accessoryLinesAreManyAndComplete() {
        for (lang in listOf("pt", "en", "es", "fr")) {
            val t = Texts(lang)
            for (a in Accessories.all) {
                val wear = AccSay.wearKeys(a.id)
                kotlin.test.assertTrue(wear.size >= 49, "accessory ${a.id} has ${wear.size} wear lines")
                kotlin.test.assertTrue(AccSay.offKeys(a.id).size >= 36)
                for (k in wear + AccSay.offKeys(a.id)) {
                    val raw = t.get(k)
                    kotlin.test.assertNotEquals(k, raw, "missing text $k in $lang")
                    val line = AccSay.fill(t, raw, a.id)
                    kotlin.test.assertTrue(!line.contains('{') && line.isNotEmpty(), "$lang $k: $line")
                }
                kotlin.test.assertTrue(t.get("acc_g_${a.id}") in listOf("m", "f", "mp", "fp"))
            }
            for (k in AccSay.offAllKeys()) kotlin.test.assertNotEquals(k, t.get(k))
            val rnd = kotlin.random.Random(3)
            kotlin.test.assertTrue((0 until 12).map { AccSay.wear(t, 15, false, rnd) }.toSet().size >= 10)
        }
        val pt = Texts("pt")
        kotlin.test.assertEquals("Com o gorro de Natal!", AccSay.fill(pt, "Com {o}!", 15))
        kotlin.test.assertEquals("A gravata ao pescoço", AccSay.fill(pt, "{O} ao pescoço", 30))
        kotlin.test.assertEquals("Reparaste nos óculos que trago?", AccSay.fill(pt, "Reparaste {no} que trago?", 4))
        kotlin.test.assertEquals("das orelhas de coelho", AccSay.fill(pt, "{do}", 17))
        kotlin.test.assertEquals("The Santa hat on!", AccSay.fill(Texts("en"), "{O} on!", 15))
    }

    /** Unlock all gives every accessory and cockatiel and opens every season; reset undoes it. */
    @Test fun unlockAllGivesEverything() {
        val p = progress()
        p.unlockAll()
        kotlin.test.assertEquals(Accessories.count, p.accCount())
        kotlin.test.assertTrue(Skins.all.all { p.owns(it.id) })
        kotlin.test.assertEquals(Accessories.count, Accessories.visibleIds(java.time.LocalDate.of(2026, 11, 20)).size)
        p.reset()
        kotlin.test.assertEquals(0, p.accCount())
        kotlin.test.assertTrue(Accessories.visibleIds(java.time.LocalDate.of(2026, 11, 20)).size < Accessories.count)
    }

    @Test fun wardrobeSpecialPage() {
        Accessories.clock = { java.time.LocalDate.of(2026, 12, 10) }
        val p = progress()
        for (id in Accessories.ids()) p.giveAcc(id)
        rule.setContent { Frame(LightColors) { WardrobeScreen(p, onBack = {}) } }
        shot("wardrobe-december")
    }
}
