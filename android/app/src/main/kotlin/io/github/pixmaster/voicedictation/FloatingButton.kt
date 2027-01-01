package io.github.pixmaster.voicedictation

import android.accessibilityservice.AccessibilityService
import android.annotation.SuppressLint
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.ClipData
import android.content.ClipboardManager
import android.content.pm.ServiceInfo
import android.graphics.PixelFormat
import android.os.Build
import android.view.Gravity
import android.view.MotionEvent
import android.view.ViewConfiguration
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.Toast
import kotlin.math.hypot

/**
 * A button above all apps. The accessibility service is needed to show the button
 * and to insert text into another app's field: Android offers no other way to do this.
 */
class FloatingButton : AccessibilityService() {
    private lateinit var dictation: Dictation
    private var button: MicButton? = null
    private var foreground = false

    override fun onServiceConnected() {
        dictation = Dictation(this, ::show)
        addButton()
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent) = Unit

    override fun onInterrupt() = Unit

    override fun onDestroy() {
        if (::dictation.isInitialized) dictation.cancel()
        button?.let { getSystemService(WindowManager::class.java).removeView(it) }
        button = null
        super.onDestroy()
    }

    @SuppressLint("ClickableViewAccessibility") // the tap is passed to performClick
    private fun addButton() {
        val windows = getSystemService(WindowManager::class.java)
        val size = (SIZE_DP * resources.displayMetrics.density).toInt()
        val params = WindowManager.LayoutParams(
            size,
            size,
            WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            // The button does not take focus: the cursor stays in the field where the text will be inserted.
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE,
            PixelFormat.TRANSLUCENT,
        )
        params.gravity = Gravity.TOP or Gravity.START
        val screen = windows.currentWindowMetrics.bounds
        val (x, y) = Prefs(this).position ?: (screen.width() - size to screen.height() / 3)
        params.x = x.coerceIn(0, screen.width() - size)
        params.y = y.coerceIn(0, screen.height() - size)

        val view = MicButton(this)
        view.setOnClickListener { dictation.toggle() }
        val slop = ViewConfiguration.get(this).scaledTouchSlop
        var down = floatArrayOf(0f, 0f)
        var origin = 0 to 0
        var dragging = false
        view.setOnTouchListener { _, e ->
            val (dx, dy) = e.rawX - down[0] to e.rawY - down[1]
            when (e.action) {
                MotionEvent.ACTION_DOWN -> {
                    down = floatArrayOf(e.rawX, e.rawY)
                    origin = params.x to params.y
                    dragging = false
                }
                MotionEvent.ACTION_MOVE -> {
                    dragging = dragging || hypot(dx, dy) > slop
                    if (dragging) {
                        params.x = origin.first + dx.toInt()
                        params.y = origin.second + dy.toInt()
                        windows.updateViewLayout(view, params)
                    }
                }
                MotionEvent.ACTION_UP -> if (dragging) Prefs(this).position = params.x to params.y else view.performClick()
            }
            true
        }
        windows.addView(view, params)
        button = view
    }

    private fun show(state: Dictation.State) {
        button?.state = state
        // Without this, Android gives a background service silence instead of sound.
        setForeground(state is Dictation.State.Recording)
        when (state) {
            is Dictation.State.Done -> insert(state.text)
            is Dictation.State.Failed -> toast(state.message)
            else -> Unit
        }
    }

    private fun setForeground(on: Boolean) {
        if (foreground == on) return
        foreground = on
        if (on) {
            // For an existing channel this only updates the name: the language may have changed.
            getSystemService(NotificationManager::class.java).createNotificationChannel(
                NotificationChannel(CHANNEL, text(R.string.notification), NotificationManager.IMPORTANCE_LOW),
            )
            val notification = Notification.Builder(this, CHANNEL)
                .setSmallIcon(R.drawable.mic)
                .setContentTitle(text(R.string.notification))
                .build()
            startForeground(1, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE)
        } else {
            stopForeground(STOP_FOREGROUND_REMOVE)
        }
    }

    private fun insert(text: String) {
        if (!Prefs(this).clipboard && type(text)) return
        getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText(null, text))
        val field = findFocus(AccessibilityNodeInfo.FOCUS_INPUT)?.takeIf { it.isEditable }
        if (field?.performAction(AccessibilityNodeInfo.ACTION_PASTE) != true) toast(text(R.string.copied))
    }

    /** Inserts like a keyboard, past the clipboard. Returns false if there is no field to insert into. */
    private fun type(text: String): Boolean {
        if (!CAN_TYPE) return false
        val method = inputMethod?.takeIf { it.currentInputStarted } ?: return false
        val field = method.currentInputConnection ?: return false
        field.commitText(text, 1, null)
        return true
    }

    private fun toast(text: String) = Toast.makeText(this, text, Toast.LENGTH_LONG).show()

    companion object {
        /** Before Android 13 an accessibility service can insert text only through the clipboard. */
        val CAN_TYPE = Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU
        private const val CHANNEL = "recording"
        private const val SIZE_DP = 64
    }
}
