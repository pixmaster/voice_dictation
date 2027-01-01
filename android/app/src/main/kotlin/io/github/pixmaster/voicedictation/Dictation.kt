package io.github.pixmaster.voicedictation

import android.Manifest.permission.RECORD_AUDIO
import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager.PERMISSION_GRANTED
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import android.os.Handler
import android.os.Looper
import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.concurrent.thread
import kotlin.math.log10
import kotlin.math.max
import kotlin.math.sqrt

/** Records on tap and recognizes speech. Call it from the main thread; [onState] is called there too. */
class Dictation(private val context: Context, private val onState: (State) -> Unit) {
    sealed interface State {
        data object Idle : State
        data class Recording(val level: Float) : State
        data object Processing : State
        data class Done(val text: String) : State
        data class Failed(val message: String) : State
    }

    private class Job {
        @Volatile var stop = false
    }

    private val main = Handler(Looper.getMainLooper())
    private var job: Job? = null
    var state: State = State.Idle
        private set

    fun toggle() = when (state) {
        is State.Recording -> job?.stop = true
        State.Processing -> Unit
        else -> start()
    }

    /** Drops the recording or recognition without a result. */
    fun cancel() {
        job?.stop = true
        job = null
        main.removeCallbacksAndMessages(null)
        update(State.Idle)
    }

    private fun start() {
        main.removeCallbacksAndMessages(null)
        if (context.checkSelfPermission(RECORD_AUDIO) != PERMISSION_GRANTED) {
            return update(State.Failed(context.text(R.string.no_mic)))
        }
        val job = Job().also { this.job = it }
        val lang = Prefs(context).lang
        val uiLang = context.text(R.string.lang)
        update(State.Recording(0f))
        thread { runCatching { Stt.load(uiLang, lang) } } // the model has time to load while the person is speaking
        thread {
            val result = runCatching {
                val pcm = record(job) { post(job, State.Recording(it)) }
                post(job, State.Processing)
                Stt.load(uiLang, lang)
                val said = Stt.transcribe(pcm, lang).trim().ifEmpty { error(context.text(R.string.no_speech)) }
                if (Prefs(context).trailingSpace) "$said " else said
            }
            post(job, result.fold({ State.Done(it) }, { State.Failed(it.message ?: it.toString()) }))
        }
    }

    private fun post(job: Job, state: State) = main.post { if (this.job === job) update(state) }

    private fun update(new: State) {
        state = new
        onState(new)
        // Show the outcome briefly, then the button is ready to record again.
        if (new is State.Done || new is State.Failed) {
            main.postDelayed({ update(State.Idle) }, if (new is State.Done) 1200 else 3000)
        }
    }

    @SuppressLint("MissingPermission") // checked in start()
    private fun record(job: Job, onLevel: (Float) -> Unit): FloatArray {
        fakeRecording()?.let { return it }
        val rate = Stt.SAMPLE_RATE
        val (channel, format) = AudioFormat.CHANNEL_IN_MONO to AudioFormat.ENCODING_PCM_FLOAT
        val buffer = max(AudioRecord.getMinBufferSize(rate, channel, format), rate * Float.SIZE_BYTES)
        val mic = AudioRecord(MediaRecorder.AudioSource.VOICE_RECOGNITION, rate, channel, format, buffer)
        try {
            check(mic.state == AudioRecord.STATE_INITIALIZED) { context.text(R.string.mic_busy) }
            mic.startRecording()
            val chunks = ArrayList<FloatArray>()
            // A forgotten recording ends by itself and is recognized.
            while (!job.stop && chunks.size < MAX_CHUNKS) {
                val chunk = FloatArray(CHUNK)
                val n = mic.read(chunk, 0, CHUNK, AudioRecord.READ_BLOCKING)
                check(n >= 0) { context.text(R.string.mic_busy) }
                chunks += if (n == CHUNK) chunk else chunk.copyOf(n)
                onLevel(level(chunk))
            }
            val pcm = FloatArray(chunks.sumOf { it.size })
            chunks.fold(0) { at, c -> c.copyInto(pcm, at); at + c.size }
            return pcm
        } finally {
            mic.release()
        }
    }

    /** Testing without a microphone, debug build only: files/fake_mic.f32 replaces the recording. */
    private fun fakeRecording(): FloatArray? {
        val debug = context.applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0
        val file = File(context.filesDir, "fake_mic.f32")
        if (!debug || !file.exists()) return null
        val floats = ByteBuffer.wrap(file.readBytes()).order(ByteOrder.LITTLE_ENDIAN).asFloatBuffer()
        return FloatArray(floats.remaining()).also(floats::get)
    }

    companion object {
        /** 50 ms. */
        private const val CHUNK = Stt.SAMPLE_RATE / 20
        private const val MAX_CHUNKS = 10 * 60 * 20

        /** Loudness 0..1: from silence (-50 dB) to loud speech (-10 dB). */
        fun level(pcm: FloatArray): Float {
            if (pcm.isEmpty()) return 0f
            val rms = sqrt(pcm.fold(0f) { sum, x -> sum + x * x } / pcm.size)
            return ((20 * log10(max(rms, 1e-6f)) + 50) / 40).coerceIn(0f, 1f)
        }
    }
}
