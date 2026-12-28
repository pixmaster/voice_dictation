package io.github.pixmaster.voicedictation

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.os.SystemClock
import android.util.AttributeSet
import android.view.View
import kotlin.math.min

/** Round record button: the color and icon show the state, the ring around it shows the loudness. */
class MicButton @JvmOverloads constructor(context: Context, attrs: AttributeSet? = null) : View(context, attrs) {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)

    var state: Dictation.State = Dictation.State.Idle
        set(value) {
            field = value
            contentDescription = context.text(
                when (value) {
                    is Dictation.State.Recording -> R.string.listening
                    Dictation.State.Processing -> R.string.processing
                    else -> R.string.idle
                },
            )
            invalidate()
        }

    init {
        isClickable = true
        state = Dictation.State.Idle
    }

    override fun onDraw(canvas: Canvas) {
        val (color, icon) = when (state) {
            Dictation.State.Idle -> R.color.idle to R.drawable.mic
            is Dictation.State.Recording -> R.color.recording to R.drawable.stop
            Dictation.State.Processing -> R.color.busy to R.drawable.wait
            is Dictation.State.Done -> R.color.done to R.drawable.done
            is Dictation.State.Failed -> R.color.busy to R.drawable.error
        }
        val (cx, cy) = width / 2f to height / 2f
        val radius = min(width, height) * 0.38f
        (state as? Dictation.State.Recording)?.let {
            paint.color = context.getColor(R.color.idle)
            paint.alpha = 110
            canvas.drawCircle(cx, cy, radius * (1 + 0.3f * it.level), paint)
        }
        paint.color = context.getColor(color)
        canvas.drawCircle(cx, cy, radius, paint)

        val half = (radius * 0.55f).toInt()
        val drawable = context.getDrawable(icon)!!
        drawable.setBounds(cx.toInt() - half, cy.toInt() - half, cx.toInt() + half, cy.toInt() + half)
        val spinning = state == Dictation.State.Processing
        val angle = if (spinning) SystemClock.uptimeMillis() % 800 * 360f / 800 else 0f
        canvas.save()
        canvas.rotate(angle, cx, cy)
        drawable.draw(canvas)
        canvas.restore()
        if (spinning) postInvalidateOnAnimation()
    }
}
