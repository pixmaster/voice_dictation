package io.github.pixmaster.voicedictation

/** The Rust core (crates/stt-android). Calls take a long time: never make them from the main thread. */
object Stt {
    const val SAMPLE_RATE = 16_000

    init {
        System.loadLibrary("stt_android")
    }

    /** Loads the model for [lang] if it is not loaded yet. [uiLang]: the language of error messages, from then on. */
    @JvmStatic external fun load(uiLang: String, lang: String)

    /** [pcm]: mono 16 kHz. An empty string means there is no speech. */
    @JvmStatic external fun transcribe(pcm: FloatArray, lang: String): String
}
