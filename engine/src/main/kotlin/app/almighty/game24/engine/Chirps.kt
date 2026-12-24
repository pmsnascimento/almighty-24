// Synthesizer for the cockatiel sounds: pure code, no sound files.
package app.almighty.game24.engine

import kotlin.math.PI
import kotlin.math.max
import kotlin.math.pow
import kotlin.math.sin

/**
 * Bird sounds made by a small synthesizer, so no sound files are needed. Every seed gives a
 * different sound (pitch, glide, trill, speed, tone), so the cockatiel never sounds the same twice.
 * Mono, 16 bit, [RATE] samples per second.
 */
object Chirps {
    const val RATE = 22050

    /**
     * Piu: one short call. Tweet: a few notes. Trill: quick flutter. Happy: climbing notes. Win: a long
     * celebration. Soft: a small call. Peep: a tiny peep for every word. Whistle: a pure tune with vibrato.
     * Call: the contact call, repeated. Warble: small motifs repeated with changes. Cheer: a bright rise for
     * a good move. Pet: a soft happy sound for a stroke. Crack and Rustle are no bird sounds: an egg shell that
     * cracks and wrapping paper that rustles.
     */
    enum class Kind { Piu, Tweet, Trill, Happy, Win, Soft, Peep, Whistle, Call, Warble, Cheer, Pet, Crack, Rustle }

    /** One note of a bird sound: when it starts, how long it is, its pitch glide, vibrato, tremolo and overtones. */
    private data class Syl(
        val gap: Double, val dur: Double, val f0: Double, val f1: Double, val arch: Double,
        val vibRate: Double, val vibDepth: Double, val tremRate: Double, val tremDepth: Double,
        val h2: Double, val h3: Double, val gain: Double,
    )

    /** Seeded random numbers for the sound maker, so one seed always gives the same sound. */
    private class Dice(seed: Long) {
        private val r = Rng(seed)
        /** A random decimal number between [a] and [b]. */
        fun d(a: Double, b: Double) = a + (b - a) * ((r.nextLong() ushr 11).toDouble() / (1L shl 53).toDouble())
        /** A random whole number from [a] to [b], both included. */
        fun i(a: Int, b: Int) = r.nextInt(a, b + 1)
    }

    /** Frequency factor for [n] half steps (12 half steps are one octave). */
    private fun semi(n: Double) = 2.0.pow(n / 12.0)

    /** One note. [slow] gives a pure whistle with a slow vibrato, otherwise a quick flutter with more overtones. */
    private fun note(d: Dice, gap: Double, dur: Double, f0: Double, ratio: Double, gain: Double, vib: Double, arch: Double, trem: Double, slow: Boolean = false): Syl {
        val vr = if (slow) d.d(4.5, 7.5) else d.d(18.0, 55.0)
        val h2 = d.d(0.1, 0.45) * (if (slow) 0.35 else 1.0)
        val h3 = d.d(0.0, 0.2) * (if (slow) 0.3 else 1.0)
        val tr = d.d(14.0, 30.0)
        return Syl(gap, dur, f0, f0 * ratio, arch, vr, vib, tr, trem, h2, h3, gain)
    }

    /** Copy of a motif, moved by [st] half steps and played [tempo] times as long, starting after [gap] seconds. */
    private fun again(m: List<Syl>, st: Double, tempo: Double, gap: Double): List<Syl> {
        val k = semi(st)
        return m.mapIndexed { i, s -> s.copy(gap = if (i == 0) gap else s.gap * tempo, dur = s.dur * tempo, f0 = s.f0 * k, f1 = s.f1 * k) }
    }

    /** A short run of notes that walks up and down by half steps. */
    private fun phrase(d: Dice, fc: Double, n: Int, slow: Boolean, durMin: Double, durMax: Double, stMin: Int, stMax: Int, climb: Boolean): List<Syl> {
        val out = ArrayList<Syl>()
        var f = fc * d.d(0.7, 0.95)
        for (k in 0 until n) {
            val gap = if (k == 0) 0.0 else d.d(0.012, 0.05)
            val dur = d.d(durMin, durMax)
            val r = d.d(0.9, 1.25)
            val g = d.d(0.6, 0.9)
            val v = if (slow) d.d(0.012, 0.035) else d.d(0.0, 0.02)
            out += note(d, gap, dur, f, r, g, v, 0.0, if (slow) d.d(0.0, 0.08) else 0.0, slow)
            val step = d.i(stMin, stMax)
            f *= semi((if (climb || d.i(0, 2) > 0) step else -step).toDouble())
            if (f > 4600.0) f *= 0.5
            if (f < 1500.0) f *= 2.0
        }
        return out
    }

    /** A last longer note after a motif, so the sound ends in a natural way. */
    private fun tail(m: List<Syl>, d: Dice, fc: Double, slow: Boolean): Syl {
        val dur = d.d(0.16, 0.34)
        val f = m.last().f1 * d.d(1.0, 1.3)
        val r = d.d(0.8, 1.2)
        val v = d.d(0.02, 0.05)
        val a = d.d(0.0, 0.15)
        return note(d, d.d(0.02, 0.06), dur, minOf(f, 4800.0), r, 0.85, v, a, 0.0, slow)
    }

    /** Plans the notes of a sound kind. The plan is only data; [render] turns it into samples. */
    private fun plan(kind: Kind, d: Dice): List<Syl> {
        val fc = d.d(2300.0, 3700.0)
        val out = ArrayList<Syl>()
        when (kind) {
            // Piu: two short notes, sometimes a third one.
            Kind.Piu -> {
                val dur = d.d(0.07, 0.11); val f = fc * d.d(0.8, 0.95); val r = d.d(1.25, 1.65); val g = d.d(0.7, 0.9); val v = d.d(0.0, 0.02)
                out += note(d, 0.0, dur, f, r, g, v, 0.0, 0.0)
                val gap = d.d(0.0, 0.02); val dur2 = d.d(0.09, 0.16); val f2 = fc * d.d(1.1, 1.3); val r2 = d.d(0.55, 0.85); val g2 = d.d(0.55, 0.8); val v2 = d.d(0.0, 0.03)
                out += note(d, gap, dur2, f2, r2, g2, v2, 0.0, 0.0)
                if (d.i(0, 3) == 0) {
                    val gap3 = d.d(0.04, 0.09); val dur3 = d.d(0.06, 0.1); val f3 = fc * d.d(0.9, 1.1); val r3 = d.d(0.6, 0.9)
                    out += note(d, gap3, dur3, f3, r3, 0.5, 0.0, 0.0, 0.0)
                }
            }
            // Peep: one tiny note.
            Kind.Peep -> {
                val dur = d.d(0.045, 0.09); val f = fc * d.d(0.9, 1.25); val r = d.d(0.7, 1.5); val v = d.d(0.0, 0.03)
                out += note(d, 0.0, dur, f, r, 0.8, v, 0.0, 0.0)
            }
            // Tweet: three to six short notes with different shapes.
            Kind.Tweet -> {
                val n = d.i(3, 6)
                for (k in 0 until n) {
                    val gap = if (k == 0) 0.0 else d.d(0.03, 0.09)
                    val dur = d.d(0.045, 0.095); val f = fc * d.d(0.85, 1.2); val shape = d.i(0, 2)
                    val r = when (shape) { 0 -> d.d(1.2, 1.5); 1 -> d.d(0.65, 0.85); else -> d.d(0.95, 1.1) }
                    val g = d.d(0.6, 0.9); val v = d.d(0.0, 0.03); val a = if (shape == 2) d.d(0.1, 0.3) else 0.0
                    out += note(d, gap, dur, f, r, g, v, a, 0.0)
                }
            }
            // Trill: many very short notes that go up and down quickly.
            Kind.Trill -> {
                val n = d.i(8, 16)
                for (k in 0 until n) {
                    val gap = if (k == 0) 0.0 else d.d(0.008, 0.02)
                    val dur = d.d(0.022, 0.04)
                    val f = fc * (if (k % 2 == 0) d.d(1.0, 1.1) else d.d(0.82, 0.92))
                    val r = if (k % 2 == 0) d.d(0.8, 0.95) else d.d(1.1, 1.3)
                    val g = d.d(0.55, 0.8); val v = d.d(0.02, 0.06)
                    out += note(d, gap, dur, f, r, g, v, 0.0, 0.0)
                }
            }
            // Happy: notes that climb step by step.
            Kind.Happy -> {
                var f = fc * 0.75
                val n = d.i(4, 7)
                for (k in 0 until n) {
                    val last = k == n - 1
                    val gap = if (k == 0) 0.0 else d.d(0.02, 0.05)
                    val dur = if (last) d.d(0.14, 0.24) else d.d(0.07, 0.11)
                    val r = d.d(1.04, 1.16); val g = d.d(0.6, 0.85)
                    val v = if (last) d.d(0.02, 0.05) else 0.0
                    val a = if (last) d.d(0.05, 0.2) else 0.0
                    out += note(d, gap, dur, f, r, g, v, a, 0.0)
                    f *= semi(d.i(2, 4).toDouble())
                    if (f > 4700.0) f *= 0.5
                }
            }
            // Soft: one quiet, gentle note.
            Kind.Soft -> {
                val dur = d.d(0.12, 0.2); val f = fc * d.d(0.7, 0.9); val r = d.d(0.5, 0.8); val g = d.d(0.3, 0.45); val a = d.d(0.0, 0.05)
                out += note(d, 0.0, dur, f, r, g, 0.0, a, d.d(0.0, 0.1))
            }
            // Pet: two or three soft notes that rise a little.
            Kind.Pet -> {
                val n = d.i(2, 3)
                var f = fc * d.d(0.7, 0.85)
                for (k in 0 until n) {
                    val gap = if (k == 0) 0.0 else d.d(0.03, 0.07)
                    val dur = d.d(0.09, 0.17); val r = d.d(1.05, 1.3); val g = d.d(0.35, 0.5); val v = d.d(0.005, 0.02)
                    out += note(d, gap, dur, f, r, g, v, d.d(0.0, 0.08), d.d(0.05, 0.2), true)
                    f *= semi(d.i(1, 4).toDouble())
                }
            }
            // Whistle: a pure tune that is repeated with small changes.
            Kind.Whistle -> {
                val m = phrase(d, fc, d.i(3, 4), true, 0.1, 0.2, 1, 4, false)
                out += m
                val times = d.i(1, 2)
                var base: List<Syl> = m
                for (t in 0 until times) {
                    val st = d.i(-3, 3).toDouble(); val tempo = d.d(0.9, 1.15); val gap = d.d(0.06, 0.14)
                    base = again(base, st, tempo, gap)
                    out += base
                }
                out += tail(out, d, fc, true)
            }
            // Call: the contact call, an up and down motif that is repeated.
            Kind.Call -> {
                val n = d.i(2, 4)
                val dur = d.d(0.1, 0.17); val f = fc * d.d(0.7, 0.85); val up = d.d(1.35, 1.9); val dn = d.d(0.5, 0.7); val v = d.d(0.02, 0.05)
                val el = listOf(note(d, 0.0, dur, f, up, 0.85, v, 0.0, 0.0, true), note(d, d.d(0.0, 0.02), dur * d.d(0.9, 1.4), f * up, dn, 0.75, v, 0.0, 0.0, true))
                out += el
                for (k in 1 until n) {
                    val st = d.i(-2, 3).toDouble(); val gap = d.d(0.07, 0.16)
                    out += again(el, st, d.d(0.9, 1.15), gap)
                }
            }
            // Warble: small motifs repeated with changes.
            Kind.Warble -> {
                val a = phrase(d, fc, d.i(2, 3), false, 0.05, 0.1, 1, 5, false)
                out += a
                val ta = d.i(1, 3)
                for (t in 0 until ta) out += again(a, d.i(-3, 3).toDouble(), d.d(0.9, 1.2), d.d(0.04, 0.1))
                val b = phrase(d, fc * d.d(0.95, 1.2), d.i(3, 4), false, 0.04, 0.09, 1, 4, true)
                out += again(b, 0.0, 1.0, d.d(0.08, 0.16))
                out += again(b, d.i(-2, 2).toDouble(), d.d(0.9, 1.1), d.d(0.04, 0.1))
            }
            // Cheer: a bright rising phrase with a closing note.
            Kind.Cheer -> {
                val m = phrase(d, fc, d.i(3, 4), false, 0.06, 0.1, 2, 5, true)
                out += m
                out += tail(m, d, fc, false)
            }
            // Win: a phrase, a whistle, a trill and a long last note.
            Kind.Win -> {
                val m = phrase(d, fc, d.i(3, 4), false, 0.06, 0.1, 2, 4, true)
                out += m
                val w = phrase(d, fc, d.i(3, 4), true, 0.1, 0.2, 1, 4, false)
                out += again(w, 0.0, 1.0, d.d(0.1, 0.2))
                out += again(w, d.i(2, 5).toDouble(), d.d(0.85, 1.05), d.d(0.06, 0.12))
                val trillN = d.i(8, 12)
                for (k in 0 until trillN) {
                    val gap = if (k == 0) d.d(0.1, 0.18) else d.d(0.008, 0.02)
                    val dur = d.d(0.022, 0.04)
                    val f = fc * (if (k % 2 == 0) d.d(1.0, 1.1) else d.d(0.82, 0.92))
                    val r = if (k % 2 == 0) d.d(0.8, 0.95) else d.d(1.1, 1.3)
                    out += note(d, gap, dur, f, r, d.d(0.55, 0.8), d.d(0.02, 0.06), 0.0, 0.0)
                }
                val dur = d.d(0.3, 0.5); val f = fc * d.d(1.2, 1.4); val v = d.d(0.02, 0.04)
                out += note(d, d.d(0.05, 0.12), dur, minOf(f, 4600.0), d.d(0.95, 1.1), 0.9, v, d.d(0.0, 0.1), 0.0, true)
            }
            Kind.Crack, Kind.Rustle -> {} // made by foley()
        }
        return out
    }

    /** One small noise hit of a prop. */
    private class Hit(val gap: Double, val dur: Double, val body: Double, val gain: Double, val bright: Double)

    /** Plans the noise hits for the egg crack and the paper rustle. */
    private fun foleyPlan(kind: Kind, d: Dice): List<Hit> {
        val out = ArrayList<Hit>()
        if (kind == Kind.Crack) {
            val n = d.i(2, 3)
            for (k in 0 until n) {
                val first = k == 0
                val gap = if (first) 0.0 else d.d(0.012, 0.045)
                val dur = if (first) d.d(0.05, 0.09) else d.d(0.03, 0.07)
                val body = d.d(140.0, 260.0)
                val gain = if (first) d.d(0.7, 1.0) else d.d(0.5, 0.8)
                val bright = d.d(0.55, 0.85)
                out += Hit(gap, dur, body, gain, bright)
            }
        } else {
            val n = d.i(5, 9)
            for (k in 0 until n) {
                val gap = if (k == 0) 0.0 else d.d(0.006, 0.03)
                val dur = d.d(0.01, 0.025)
                val gain = d.d(0.3, 0.7)
                val bright = d.d(0.3, 0.6)
                out += Hit(gap, dur, 0.0, gain, bright)
            }
        }
        return out
    }

    /** Makes the samples of a noise sound (crack or rustle) from its plan. */
    private fun foley(kind: Kind, d: Dice): ShortArray {
        val hits = foleyPlan(kind, d)
        val total = hits.sumOf { it.gap + it.dur } + 0.03
        val out = FloatArray((total * RATE).toInt() + 1)
        var pos = 0.0
        for (h in hits) {
            pos += h.gap
            val start = (pos * RATE).toInt()
            val n = (h.dur * RATE).toInt()
            var lp = 0.0
            for (k in 0 until n) {
                val u = k.toDouble() / n
                val t = k.toDouble() / RATE
                val noise = d.d(-1.0, 1.0)
                lp += 0.3 * (noise - lp)
                var v = noise * h.bright + lp * (1.0 - h.bright)
                if (h.body > 0.0) v += 0.6 * sin(2.0 * PI * h.body * t) * kotlin.math.exp(-u * 9.0)
                val attack = minOf(k.toDouble() / (0.001 * RATE), 1.0)
                val env = attack * kotlin.math.exp(-u * 7.0)
                if (start + k < out.size) out[start + k] += (v * env * h.gain).toFloat()
            }
            pos += h.dur
        }
        // Scale the loudest sample to a safe level and convert to 16 bit.
        val peak = max(out.maxOf { kotlin.math.abs(it) }, 0.0001f)
        val quiet = if (kind == Kind.Rustle) 0.45f else 0.9f
        val scale = 0.8f * 32767f / peak * quiet
        return ShortArray(out.size) { (out[it] * scale).toInt().coerceIn(-32767, 32767).toShort() }
    }

    /** The sound for [seed], as 16 bit samples. About 0.05 to 3.5 seconds. */
    fun render(kind: Kind, seed: Long, male: Boolean = false): ShortArray {
        // A boy cockatiel has a slightly lower voice.
        val pitch = if (male) 0.84 else 1.0
        val d = Dice(seed * 31 + kind.ordinal + 1)
        if (kind == Kind.Crack || kind == Kind.Rustle) return foley(kind, d)
        // Plan the notes, then add the waves of all notes into one buffer.
        val syls = plan(kind, d)
        val total = syls.sumOf { it.gap + it.dur } + 0.03
        val out = FloatArray((total * RATE).toInt() + 1)
        var pos = 0.0
        for (s in syls) {
            pos += s.gap
            val start = (pos * RATE).toInt()
            val n = (s.dur * RATE).toInt()
            var phase = 0.0
            for (k in 0 until n) {
                val u = k.toDouble() / n
                val t = k.toDouble() / RATE
                val glide = s.f0 + (s.f1 - s.f0) * u + s.arch * s.f0 * sin(PI * u)
                val f = glide * pitch * (1.0 + s.vibDepth * sin(2.0 * PI * s.vibRate * t))
                phase += 2.0 * PI * f / RATE
                var v = sin(phase)
                if (f * 2 < 10500) v += s.h2 * sin(2.0 * phase)
                if (f * 3 < 10500) v += s.h3 * sin(3.0 * phase)
                // Smooth rise and fall, so there are no clicks. The tremolo gives the flutter a living edge.
                val env = sin(PI * u).pow(0.55) * (1.0 - 0.35 * u) * (1.0 - s.tremDepth + s.tremDepth * sin(2.0 * PI * s.tremRate * t))
                if (start + k < out.size) out[start + k] += (v * env * s.gain).toFloat()
            }
            pos += s.dur
        }
        // Scale the loudest sample to a safe level and convert to 16 bit.
        val peak = max(out.maxOf { kotlin.math.abs(it) }, 0.0001f)
        val quiet = when (kind) { Kind.Soft -> 0.6f; Kind.Pet -> 0.55f; Kind.Peep -> 0.7f; else -> 1f }
        val scale = 0.8f * 32767f / peak * quiet
        return ShortArray(out.size) { (out[it] * scale).toInt().coerceIn(-32767, 32767).toShort() }
    }

    /** A WAV file in memory, for platforms that play files. */
    fun wav(samples: ShortArray): ByteArray {
        val n = samples.size * 2
        val b = java.nio.ByteBuffer.allocate(44 + n).order(java.nio.ByteOrder.LITTLE_ENDIAN)
        b.put("RIFF".toByteArray()).putInt(36 + n).put("WAVEfmt ".toByteArray()).putInt(16).putShort(1).putShort(1).putInt(RATE).putInt(RATE * 2).putShort(2).putShort(16)
        b.put("data".toByteArray()).putInt(n)
        for (s in samples) b.putShort(s)
        return b.array()
    }

    /** How strong the buzz of a sound is, in percent. A small peep gives no buzz at all. */
    private fun buzzPercent(kind: Kind) = when (kind) {
        Kind.Win, Kind.Crack -> 100
        Kind.Cheer, Kind.Happy, Kind.Warble, Kind.Whistle, Kind.Trill -> 80
        Kind.Call, Kind.Tweet, Kind.Piu -> 65
        Kind.Pet, Kind.Soft -> 45
        Kind.Rustle -> 40
        Kind.Peep -> 0
    }

    /**
     * A vibration that follows the loudness of a sound, so touch and sound stay together.
     * The sound is cut in steps of 20 ms; each step gets a strength from 0 to 255 (0 means still).
     * At most 3 seconds. Returns the strengths, one per step. An empty list means no buzz.
     * The Rust version does exactly the same.
     */
    fun haptic(pcm: ShortArray, kind: Kind): IntArray {
        val pct = buzzPercent(kind)
        if (pct == 0) return IntArray(0)
        val step = RATE / 50
        val n = minOf((pcm.size + step - 1) / step, 150)
        val rms = DoubleArray(n)
        var peak = 0.0
        for (i in 0 until n) {
            var sum = 0.0; var c = 0
            for (j in i * step until minOf((i + 1) * step, pcm.size)) { val v = pcm[j].toDouble(); sum += v * v; c++ }
            rms[i] = if (c == 0) 0.0 else Math.sqrt(sum / c)
            if (rms[i] > peak) peak = rms[i]
        }
        if (peak < 1.0) return IntArray(0)
        return IntArray(n) {
            val a = Math.round(Math.sqrt(rms[it] / peak) * 255.0 * pct / 100.0).toInt()
            if (a < 35) 0 else a
        }
    }

    // ---- Vibration patterns for key moments. One value per 20 ms, 0 = still, 255 = strongest. ----
    /** A small tap: a correct step in the game. */
    val BUZZ_TICK = intArrayOf(230, 230)
    /** A little longer: the 24 was reached, or a party starts. */
    val BUZZ_FINISH = IntArray(9) { 255 }
    /** Three taps: the egg or the present opens and what is inside comes out. */
    val BUZZ_TRIPLE = intArrayOf(255, 255, 255, 0, 0, 0, 255, 255, 255, 0, 0, 0, 255, 255, 255)

    /** The vibration levels of the setting: off, low, medium, high. */
    private val BUZZ_LEVELS = doubleArrayOf(0.0, 0.45, 0.75, 1.0)

    /** Makes a pattern weaker for the chosen [level] (0 off, 1 low, 2 medium, 3 high). A step that is still felt never goes under 30. */
    fun buzzScaled(steps: IntArray, level: Int): IntArray {
        val k = BUZZ_LEVELS[level.coerceIn(0, 3)]
        if (k == 0.0) return IntArray(0)
        return IntArray(steps.size) { if (steps[it] == 0) 0 else Math.round(steps[it] * k).toInt().coerceIn(30, 255) }
    }
}
