package io.github.pixmaster.voicedictation

import android.inputmethodservice.InputMethodService
import android.view.View
import android.view.inputmethod.EditorInfo
import android.widget.Button
import android.widget.TextView

/** Voice input in place of a keyboard: records, inserts the text and returns to the previous keyboard. */
class VoiceInput : InputMethodService() {
    private lateinit var dictation: Dictation
    private var button: MicButton? = null
    private var status: TextView? = null
    private var keyboard: Button? = null
    private var startedItself = false

    override fun onCreate() {
        super.onCreate()
        dictation = Dictation(this, ::show)
    }

    override fun onCreateInputView(): View {
        val view = layoutInflater.inflate(R.layout.voice_input, null)
        button = view.findViewById<MicButton>(R.id.mic).apply { setOnClickListener { dictation.toggle() } }
        status = view.findViewById(R.id.status)
        keyboard = view.findViewById<Button>(R.id.keyboard).apply { setOnClickListener { leave() } }
        view.setOnApplyWindowInsetsListener { v, insets ->
            v.setPadding(0, 0, 0, insets.systemWindowInsetBottom)
            insets
        }
        show(dictation.state)
        return view
    }

    /** The panel is needed even with a physical keyboard connected, which is no substitute for dictation. */
    override fun onEvaluateInputViewShown(): Boolean {
        super.onEvaluateInputViewShown()
        return true
    }

    override fun onStartInputView(info: EditorInfo, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        // The view is created once, and the interface language may have changed since then.
        keyboard?.text = text(R.string.keyboard)
        if (dictation.state == Dictation.State.Idle) show(dictation.state)
        // People open voice input to start speaking right away. But only once per opening: if it remains
        // the selected keyboard, the next fields must not turn on the microphone by themselves.
        if (!startedItself) {
            startedItself = true
            dictation.toggle()
        }
    }

    override fun onFinishInputView(finishingInput: Boolean) {
        super.onFinishInputView(finishingInput)
        dictation.cancel()
    }

    override fun onDestroy() {
        dictation.cancel()
        super.onDestroy()
    }

    private fun show(state: Dictation.State) {
        button?.state = state
        status?.text = when (state) {
            is Dictation.State.Recording -> text(R.string.listening)
            Dictation.State.Processing -> text(R.string.processing)
            is Dictation.State.Failed -> state.message
            else -> text(R.string.idle)
        }
        if (state is Dictation.State.Done) {
            currentInputConnection?.run {
                val before = getTextBeforeCursor(1, 0)
                val space = if (before.isNullOrEmpty() || before.last().isWhitespace()) "" else " "
                commitText(space + state.text, 1)
            }
            leave()
        }
    }

    private fun leave() {
        if (!switchToPreviousInputMethod()) switchToNextInputMethod(false)
    }
}
