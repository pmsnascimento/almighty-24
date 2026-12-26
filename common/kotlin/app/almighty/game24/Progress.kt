// Saved progress of the player: seeds, cockatiels, accessories and settings.
package app.almighty.game24

import app.almighty.game24.engine.Tier
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream

/** Saved state. Written atomically with a .bak copy; a corrupt file is restored from the copy. */
class Progress(dir: File) {
    private companion object {
        const val OPEN_PERCENT = 90
        /** One writer for the whole process, so a file that is opened again always sees the last write. */
        val WRITER: java.util.concurrent.ExecutorService = java.util.concurrent.Executors.newSingleThreadExecutor { r -> Thread(r, "progress-writer").apply { isDaemon = true } }
    }

    private val file = File(dir, "progress.json")
    private val bak = File(dir, "progress.json.bak")

    private val seeds = HashMap<String, Int>()
    /** 0 follow the system, 1 light, 2 dark, 3 AMOLED. */
    var theme = 0; private set
    var showSolutions = false; private set
    /** 0 follow the system, 1 Portuguese (Portugal), 2 English. */
    var language = 0; private set
    var autoUpdate = true; private set
    var muted = false; private set
    /** A boy cockatiel instead of a girl: other words in the texts and a lower voice. */
    var male = false; private set
    /** True when the games and menus should be on the left in a wide window (and the cockatiel on the right). */
    var leftHanded = false; private set
    /** True when the cockatiel may give gentle hints on her own while the player is slow. */
    var indirectHelp = true; private set
    /** Vibration that follows the sounds. */
    var haptics = 2; private set
    /** The size of everything: 0 small, 1 normal, 2 large, 3 extra large. */
    var uiSize = 1; private set
    /** True after "unlock all" in the parents menu: everything is owned and every season is open. */
    var unlocked = false; private set
    private val accOwned = linkedSetOf<Int>()
    /** Presents that were won but not opened yet. They wait in the accessories list. */
    private val giftsPending = linkedSetOf<Int>()
    /** What each cockatiel wears: head, face, neck, wing (0 is nothing), by skin id. */
    private val outfits = linkedMapOf<String, IntArray>()
    var lastCheck = 0L; private set
    var startTier = 1; private set
    private val owned = linkedSetOf(Skins.DEFAULT)
    private val hatched = HashSet<String>()
    var selectedSkin = Skins.DEFAULT; private set
    var answered = 0; private set
    var correct = 0; private set

    init { load() }

    /** Seeds are what a game gives: 3 without help, 2 with help. The best result is kept. */
    fun seedsFor(tier: Int, level: Int) = seeds["$tier-$level"] ?: 0
    /** Seeds earned in all games of a world. */
    fun worldSeeds(tier: Int) = (1..Worlds.of(tier).games).sumOf { seedsFor(tier, it) }
    /** Seeds earned in the whole game. */
    fun totalSeeds() = seeds.values.sum()

    /** An egg is full when every game in it was won once. */
    private fun eggRange(tier: Int, egg: Int): IntRange {
        val w = Worlds.of(tier)
        val first = w.firstLevel(egg)
        return first until first + w.eggs[egg].games
    }
    /** Seeds earned in the games of one egg. */
    fun eggSeeds(tier: Int, egg: Int) = eggRange(tier, egg).sumOf { seedsFor(tier, it) }
    /** The most seeds an egg can give. */
    fun eggMaxSeeds(tier: Int, egg: Int) = eggRange(tier, egg).count() * Worlds.SEEDS_PER_GAME
    /** True when every game of the egg was won at least once, with any number of seeds. */
    fun eggFull(tier: Int, egg: Int) = eggRange(tier, egg).all { seedsFor(tier, it) > 0 }
    /** True when the cockatiel of this egg was already given to the player. */
    fun eggHatched(tier: Int, egg: Int) = "$tier-$egg" in hatched
    /** True when all eggs of the world are full. */
    fun worldDone(tier: Int) = Worlds.of(tier).eggs.indices.all { eggFull(tier, it) }
    /** How much of the egg is done, from 0 to 100. */
    fun eggPercent(tier: Int, egg: Int) = eggSeeds(tier, egg) * 100 / eggMaxSeeds(tier, egg)

    /** An egg opens when the one before it has 90% of its seeds. The cockatiel is ready when every game of the egg was won once. */
    fun eggOpen(tier: Int, egg: Int): Boolean = when {
        tier < startTier || (tier == startTier && egg == 0) -> true
        egg > 0 -> eggPercent(tier, egg - 1) >= OPEN_PERCENT
        else -> tier <= 1 || eggPercent(tier - 1, Worlds.of(tier - 1).eggs.lastIndex) >= OPEN_PERCENT
    }
    /** A world is open when its first egg is open. */
    fun worldOpen(tier: Int) = eggOpen(tier, 0)
    /**
     * A game is open when its egg is open and the game before it was played (the first game of an egg is always
     * open).
     */
    fun levelOpen(tier: Int, level: Int): Boolean {
        val w = Worlds.of(tier)
        val egg = w.eggOf(level)
        return eggOpen(tier, egg) && (level == w.firstLevel(egg) || seedsFor(tier, level - 1) > 0 || tier < startTier)
    }

    /** True when the player has this cockatiel. */
    fun owns(id: String) = id in owned

    /** When the egg that holds this game is full for the first time, its cockatiel hatches. Returns it, or null. */
    fun claimEgg(tier: Int, level: Int): Skin? = hatchEgg(tier, Worlds.of(tier).eggOf(level))

    /** The cockatiel waiting in a full egg that has not been opened yet (it stays closed until the player opens it), or null. */
    fun pendingEgg(tier: Int, level: Int): Skin? = Worlds.of(tier).eggOf(level).let { if (eggPending(tier, it)) Worlds.of(tier).eggs[it].skin else null }

    /** True when the egg is full but still closed. It stays so until the player opens it, even after leaving the game. */
    fun eggPending(tier: Int, egg: Int) = eggFull(tier, egg) && !eggHatched(tier, egg)

    /** Opens a full egg: its cockatiel is now owned. Returns it, or null when the egg is not full or was opened before. */
    fun hatchEgg(tier: Int, egg: Int): Skin? {
        if (!eggPending(tier, egg)) return null
        val skin = Worlds.of(tier).eggs[egg].skin
        owned += skin.id; hatched += "$tier-$egg"; save()
        return skin
    }

    /** Makes an owned cockatiel the mascot. */
    fun select(id: String) { if (id in owned) { selectedSkin = id; save() } }

    /** Saves the seeds of a finished game. A worse result never replaces a better one. */
    fun finishLevel(tier: Int, level: Int, earned: Int) {
        val key = "$tier-$level"
        val e = earned.coerceIn(0, Worlds.SEEDS_PER_GAME)
        if (e > (seeds[key] ?: 0)) seeds[key] = e
        save()
    }

    /** Counts one times-table answer for the parents statistics. */
    fun recordAnswer(right: Boolean) { answered++; if (right) correct++; save() }
    /** Saves the language setting (0 system, then the languages of Strings.LANGS from 1). */
    fun setLanguage(l: Int) { language = l.coerceIn(0, Strings.LANGS.size); save() }
    /** Saves the theme setting (0 system, 1 light, 2 dark, 3 AMOLED). */
    fun setTheme(t: Int) { theme = t.coerceIn(0, 3); save() }
    /** Saves the sound on or off setting. */
    fun setMuted(on: Boolean) { muted = on; save() }
    /** Saves whether the cockatiel is a boy, and tells the drawing code. */
    fun setLeftHanded(on: Boolean) { leftHanded = on; save() }
    fun setIndirectHelp(on: Boolean) { indirectHelp = on; save() }
    fun setHaptics(level: Int) { haptics = level.coerceIn(0, 3); save() }
    fun setUiSize(i: Int) { uiSize = i.coerceIn(0, UI_SIZES.size - 1); save() }
    fun setMale(on: Boolean) { male = on; Look.male = on; save() }
    /** True when the player has this accessory. */
    fun ownsAcc(id: Int) = id in accOwned
    /** For looking at everything: gives every accessory and every cockatiel, and opens every season. Reset undoes it. */
    fun unlockAll() {
        for (a in Accessories.all) accOwned += a.id
        for (s in Skins.all) owned += s.id
        unlocked = true; Accessories.showAll = true; publish(); save()
    }
    /** Adds an accessory to the player's wardrobe. */
    fun giveAcc(id: Int) { accOwned += id; giftsPending -= id; save() }
    fun addPendingGift(id: Int) { if (id !in accOwned) { giftsPending += id; save() } }
    fun hasPendingGift(id: Int) = id in giftsPending && id !in accOwned
    fun pendingGifts(): List<Int> = giftsPending.filter { it !in accOwned }
    /** How many accessories the player has. */
    fun accCount() = accOwned.size
    /** A copy of what this cockatiel wears (head, face, neck, wing). */
    fun outfit(skin: String): IntArray = outfits[skin]?.copyOf() ?: IntArray(4)
    /** Gives the drawing code a fresh copy of all outfits, so the screens redraw. */
    private fun publish() { Look.outfits = outfits.mapValues { it.value.copyOf() } }
    /** Puts an accessory on a cockatiel, or takes it off when it is already on. It goes to its own place. */
    fun wear(skin: String, id: Int) {
        val slot = Accessories.slotOf(id)?.ordinal ?: return
        if (id !in accOwned) return
        val o = outfits.getOrPut(skin) { IntArray(4) }
        o[slot] = if (o[slot] == id) 0 else id
        publish(); save()
    }
    /** Puts an accessory on without taking it off. */
    fun putOn(skin: String, id: Int) {
        val slot = Accessories.slotOf(id)?.ordinal ?: return
        if (id !in accOwned) return
        outfits.getOrPut(skin) { IntArray(4) }[slot] = id
        publish(); save()
    }
    /** Takes everything off one cockatiel. */
    fun strip(skin: String) { outfits.remove(skin); publish(); save() }
    /** Saves the automatic update check setting. */
    fun setAutoUpdate(on: Boolean) { autoUpdate = on; save() }
    /** Remembers when the last update check happened. */
    fun checked(nowMs: Long) { lastCheck = nowMs; save() }
    /** Saves the parents setting that shows the solution button. */
    fun setShowSolutions(on: Boolean) { showSolutions = on; save() }
    /** Saves the first world the player starts in (1 to 10). */
    fun setStartTier(t: Int) { startTier = t.coerceIn(1, Tier.COUNT); save() }
    /** Deletes all progress and goes back to the first start. */
    fun reset() { seeds.clear(); owned.clear(); owned += Skins.DEFAULT; hatched.clear(); selectedSkin = Skins.DEFAULT; startTier = 1; answered = 0; correct = 0; accOwned.clear(); giftsPending.clear(); outfits.clear(); unlocked = false; Accessories.showAll = false; publish(); save() }

    /** Writes all saved values as one JSON text. */
    private fun toJson(): String {
        val o = JSONObject()
        o.put("theme", theme).put("language", language).put("showSolutions", showSolutions).put("startTier", startTier).put("autoUpdate", autoUpdate).put("muted", muted).put("leftHanded", leftHanded).put("indirectHelp", indirectHelp).put("hapticLevel", haptics).put("uiSize", uiSize).put("unlocked", unlocked).put("male", male).put("acc", JSONArray(accOwned.toList())).put("giftsPending", JSONArray(giftsPending.toList())).put("outfit", JSONObject().also { j -> outfits.forEach { (k, v) -> if (v.any { it != 0 }) j.put(k, JSONArray(v.toList())) } }).put("lastCheck", lastCheck)
        o.put("answered", answered).put("correct", correct)
        o.put("skins", JSONArray(owned.toList())).put("hatched", JSONArray(hatched.toList())).put("selected", selectedSkin)
        o.put("seeds", JSONObject(seeds as Map<*, *>))
        return o.toString()
    }

    /** Reads the saved file. If it is damaged, the backup copy is used and the bad file is kept with a .bad name. */
    private fun load() {
        runCatching { WRITER.submit {}.get(2, java.util.concurrent.TimeUnit.SECONDS) }
        for (f in listOf(file, bak)) {
            try {
                if (!f.exists()) continue
                val o = JSONObject(f.readText())
                theme = o.optInt("theme", 0); language = o.optInt("language", 0); showSolutions = o.optBoolean("showSolutions", false); startTier = o.optInt("startTier", 1); autoUpdate = o.optBoolean("autoUpdate", true); unlocked = o.optBoolean("unlocked", false); leftHanded = o.optBoolean("leftHanded", false); indirectHelp = o.optBoolean("indirectHelp", true); haptics = if (o.has("hapticLevel")) o.optInt("hapticLevel", 2).coerceIn(0, 3) else if (o.optBoolean("haptics", true)) 2 else 0; uiSize = o.optInt("uiSize", 1).coerceIn(0, UI_SIZES.size - 1); Accessories.showAll = unlocked; muted = o.optBoolean("muted", false); male = o.optBoolean("male", false); lastCheck = o.optLong("lastCheck", 0L)
                answered = o.optInt("answered", 0); correct = o.optInt("correct", 0)
                o.optJSONArray("skins")?.let { a -> for (i in 0 until a.length()) owned += a.getString(i) }
                o.optJSONArray("acc")?.let { a -> for (i in 0 until a.length()) a.getInt(i).takeIf { Accessories.get(it) != null }?.let { accOwned += it } }
                o.optJSONArray("giftsPending")?.let { a -> for (i in 0 until a.length()) a.getInt(i).takeIf { Accessories.get(it) != null }?.let { giftsPending += it } }
                Look.male = male
                o.optJSONArray("hatched")?.let { a -> for (i in 0 until a.length()) hatched += a.getString(i) }
                selectedSkin = o.optString("selected", Skins.DEFAULT).takeIf { it in owned } ?: Skins.DEFAULT
                outfits.clear()
                val of = o.optJSONObject("outfit")
                if (of != null) {
                    of.keys().forEach { k ->
                        val a = of.optJSONArray(k) ?: return@forEach
                        val d = IntArray(4)
                        for (i in 0 until minOf(4, a.length())) { val id = a.optInt(i, 0); if (id in accOwned && Accessories.slotOf(id)?.ordinal == i) d[i] = id }
                        if (d.any { it != 0 }) outfits[k] = d
                    }
                } else {
                    // Older saves had one worn thing for the selected cockatiel.
                    val w = o.optInt("worn", 0)
                    val sl = Accessories.slotOf(w)
                    if (w in accOwned && sl != null) outfits[selectedSkin] = IntArray(4).also { it[sl.ordinal] = w }
                }
                publish()
                val s = o.optJSONObject("seeds")
                s?.keys()?.forEach { seeds[it] = s.getInt(it).coerceIn(0, Worlds.SEEDS_PER_GAME) }
                if (f === bak) file.writeText(f.readText())
                return
            } catch (e: Exception) {
                f.renameTo(File(f.path + ".bad"))
            }
        }
    }

    /**
     * Writes to a temporary file first, keeps a backup of the old file, then swaps the files, so a crash never
     * loses the save.
     */
    /** The latest text waiting to be written. Several quick changes are written once, off the main thread. */
    private val pending = java.util.concurrent.atomic.AtomicReference<String?>(null)
    private val writer get() = WRITER

    /** Saves the progress without blocking the screen. A failed write (for example a full disk) never crashes the game: the next save tries again. */
    private fun save() {
        val first = pending.getAndSet(toJson()) == null
        if (first) writer.execute { runCatching { flush() } }
    }

    /** Writes the latest text: to a temporary file first, then it replaces the old file, which stays as a backup. */
    private fun flush() {
        val text = pending.getAndSet(null) ?: return
        val tmp = File(file.path + ".tmp")
        FileOutputStream(tmp).use { it.write(text.toByteArray()); it.fd.sync() }
        if (file.exists()) file.copyTo(bak, overwrite = true)
        if (!tmp.renameTo(file)) { file.delete(); tmp.renameTo(file) }
        // A change that came while writing is written too.
        if (pending.get() != null) writer.execute { runCatching { flush() } }
    }

}
