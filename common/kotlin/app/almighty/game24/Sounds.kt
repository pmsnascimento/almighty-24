// Sound playback on Android. Sounds are made by the engine, nothing is loaded from files.
package app.almighty.game24

import android.media.AudioAttributes
import android.media.AudioFormat
import android.content.Context
import android.media.AudioTrack
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import app.almighty.game24.engine.Chirps
import app.almighty.game24.engine.Chirps.Kind
import java.util.concurrent.Executors

/**
 * Plays the cockatiel sounds. Each sound is made on the fly from a random seed (see Chirps),
 * so there are no sound files and no two calls sound the same. A small sound never cuts a big one
 * (like the win song) while the big one is still playing.
 */
object Sounds {
    @Volatile var muted = false
    /** Vibration level (a setting): 0 off, 1 low, 2 medium, 3 high. It is independent of the sound being muted. */
    @Volatile var haptics = 2
    private var vibrator: Vibrator? = null
    @Volatile private var away = false
    private val worker = Executors.newSingleThreadExecutor { r -> Thread(r, "sounds").apply { isDaemon = true } }
    private var track: AudioTrack? = null
    @Volatile private var busyUntil = 0L
    @Volatile private var busyPrio = 0
    @Volatile private var lastAct = 0L
    @Volatile private var lastTouch = System.currentTimeMillis()

    /** How important a sound is. A quieter sound never cuts a more important one. */
    private fun prio(kind: Kind) = when (kind) {
        Kind.Win -> 3
        Kind.Crack -> 2
        Kind.Rustle -> 0
        Kind.Whistle, Kind.Warble, Kind.Cheer, Kind.Happy -> 2
        Kind.Peep -> 0
        else -> 1
    }

    /** Finds the vibrator of the phone. Safe to call more than once; phones without one just never vibrate. */
    fun init(context: Context) {
        vibrator = runCatching {
            if (Build.VERSION.SDK_INT >= 31) (context.getSystemService(Context.VIBRATOR_MANAGER_SERVICE) as VibratorManager).defaultVibrator
            else @Suppress("DEPRECATION") context.getSystemService(Context.VIBRATOR_SERVICE) as Vibrator
        }.getOrNull()?.takeIf { it.hasVibrator() }
    }

    /** Makes the phone vibrate with the strengths from [Chirps.haptic]: one value per 20 ms, merged when equal. */
    private fun vibrate(raw: IntArray) {
        val v = vibrator ?: return
        val steps = Chirps.buzzScaled(raw, haptics)
        if (steps.isEmpty()) return
        val times = ArrayList<Long>(); val amps = ArrayList<Int>()
        for (a in steps) { if (amps.isNotEmpty() && amps.last() == a) times[times.size - 1] = times.last() + 20 else { times += 20L; amps += a } }
        runCatching {
            if (v.hasAmplitudeControl()) v.vibrate(VibrationEffect.createWaveform(times.toLongArray(), amps.toIntArray(), -1))
            else {
                // No strength control: on or off only. The pattern starts with a pause, then buzz, pause, buzz...
                val onOff = ArrayList<Long>(); var on = false; onOff += 0L
                for (i in amps.indices) { val now = amps[i] >= 100; if (now == on) onOff[onOff.size - 1] = onOff.last() + times[i] else { onOff += times[i]; on = now } }
                if (!on) onOff += 0L
                v.vibrate(VibrationEffect.createWaveform(onOff.toLongArray(), -1))
            }
        }
    }

    /** True while the app is not on screen: nothing is played and whatever plays now stops. */
    fun away(on: Boolean) {
        away = on
        if (on) worker.execute { runCatching { track?.let { it.stop(); it.release() }; track = null; vibrator?.cancel() } }
    }

    /** Plays a sound now, made from a new random seed. Does nothing when muted or when the app is away. */
    fun play(kind: Kind, buzz: Boolean = false) {
        val buzzes = buzz && haptics > 0
        if (away || (muted && !buzzes)) return
        val now = System.currentTimeMillis()
        val p = prio(kind)
        if (now < busyUntil && p < busyPrio) return
        val seed = System.nanoTime()
        // The sound is made and played on one background thread, so the screen never waits for it.
        worker.execute {
            runCatching {
                val pcm = Chirps.render(kind, seed, Look.male)
                busyUntil = System.currentTimeMillis() + pcm.size * 1000L / Chirps.RATE
                busyPrio = p
                track?.let { it.stop(); it.release() }
                if (muted) { if (buzzes) vibrate(Chirps.haptic(pcm, kind)); return@runCatching }
                val t = AudioTrack.Builder()
                    .setAudioAttributes(AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build())
                    .setAudioFormat(AudioFormat.Builder().setEncoding(AudioFormat.ENCODING_PCM_16BIT).setSampleRate(Chirps.RATE).setChannelMask(AudioFormat.CHANNEL_OUT_MONO).build())
                    .setBufferSizeInBytes(pcm.size * 2).setTransferMode(AudioTrack.MODE_STATIC).build()
                t.write(pcm, 0, pcm.size)
                t.setVolume(0.7f)
                t.play()
                track = t
                // The buzz starts at the same moment as the sound and follows its loudness.
                if (buzzes) vibrate(Chirps.haptic(pcm, kind))
            }
        }
    }

    /** Plays one random sound from the list. */
    private fun pick(vararg k: Kind) = play(k.random())

    // What she says with her voice. Every time she speaks there is at least a small chirp.
    fun greet() = pick(Kind.Piu, Kind.Call, Kind.Peep, Kind.Whistle, Kind.Tweet)
    /** A happy sound for a good move. */
    fun good() = pick(Kind.Cheer, Kind.Happy, Kind.Cheer, Kind.Tweet, Kind.Piu)
    /** A gentle sound for a mistake or an undo, never a sad one. */
    fun soft() = pick(Kind.Soft, Kind.Peep, Kind.Pet, Kind.Soft)
    /** A call when she gives a help. */
    fun help() = pick(Kind.Piu, Kind.Call, Kind.Peep)
    /** A tiny peep when she thinks. */
    fun think() = play(Kind.Peep)

    /** Sounds of things, not of the bird: an egg shell cracking and paper rustling. */
    fun crack() = play(Kind.Crack, buzz = true)
    /** Paper rustle for the wardrobe. */
    fun rustle() = play(Kind.Rustle)
    /** A call that asks the player to look at something. */
    fun hint() = pick(Kind.Piu, Kind.Call, Kind.Peep, Kind.Tweet)
    /** The long song for a won game. */
    fun win() { play(Kind.Win); finish() }

    // Vibration for key moments. Taps on an egg or a present buzz together with their sound (see crack and giftRustle).
    /** A small tap: a correct step in the game. */
    fun tick() = buzzNow(Chirps.BUZZ_TICK)
    /** A little longer: the 24 was reached, or a party starts. */
    fun finish() = buzzNow(Chirps.BUZZ_FINISH)
    /** Three taps: the egg or the present opens. */
    fun triple() = buzzNow(Chirps.BUZZ_TRIPLE)
    /** The rustle of a present being unwrapped, with a buzz that follows it. */
    fun giftRustle() = play(Kind.Rustle, buzz = true)
    /** The shell opens: the last crack, then three taps. */
    fun hatched() { play(Kind.Crack); triple() }
    /** The present opens: the big sound, then three taps. */
    fun giftOpened() { play(Kind.Win); triple() }
    private fun buzzNow(p: IntArray) { if (haptics > 0 && !away) worker.execute { runCatching { vibrate(p) } } }
    /** A joyful sound for a long run of right answers. */
    fun streak() = pick(Kind.Warble, Kind.Whistle, Kind.Happy, Kind.Cheer)
    /** A sound she makes alone when nobody touches the screen. */
    fun idle() = pick(Kind.Piu, Kind.Peep, Kind.Tweet, Kind.Call, Kind.Whistle, Kind.Warble, Kind.Trill, Kind.Peep)

    /** Strokes and touches. */
    fun pet() = pick(Kind.Pet, Kind.Pet, Kind.Soft, Kind.Peep)
    /** A sound for a tap on the mascot. */
    fun tap() = pick(Kind.Piu, Kind.Peep, Kind.Tweet, Kind.Call)
    /** A happy sound for a nice surprise. */
    fun delight() = pick(Kind.Happy, Kind.Trill, Kind.Cheer, Kind.Warble)

    /** The sound that goes with an act, or null when the act is silent. */
    private fun kindFor(act: Act): Kind? = when (act) {
        Act.Sing -> listOf(Kind.Whistle, Kind.Tweet, Kind.Warble, Kind.Trill).random()
        Act.Dance -> Kind.Warble
        Act.Giggle -> Kind.Trill
        Act.Twirl -> Kind.Happy
        Act.Bounce, Act.Stars -> Kind.Cheer
        Act.Hearts, Act.Nuzzle -> Kind.Pet
        Act.Wow -> Kind.Call
        Act.Hop, Act.Wink, Act.Nod -> Kind.Peep
        else -> null
    }

    /** The sound that goes with a cue from a reaction. It plays at once. */
    fun forAct(act: Act) { kindFor(act)?.let { play(it) } }

    /** The sound of an act she picks on her own. */
    fun actSound(act: Act) {
        val k = kindFor(act) ?: return
        if (k == Kind.Peep) return
        // Acts that show music notes always sing (they are only picked when singReady), so these sounds are rare.
        lastAct = System.currentTimeMillis()
        play(k)
    }

    /** Acts that make a sound on their own. */
    fun hasVoice(act: Act) = kindFor(act).let { it != null && it != Kind.Peep }

    /** True when enough time has passed since her last sound-making act, so the next one is not too soon. */
    fun singReady() = System.currentTimeMillis() - lastAct > 16_000 && System.currentTimeMillis() - lastTouch < 90_000

    /** Called for every touch. After a minute and a half of nothing she stops singing on her own. */
    fun touched() { lastTouch = System.currentTimeMillis() }
}
