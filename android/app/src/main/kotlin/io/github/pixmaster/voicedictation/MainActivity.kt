package io.github.pixmaster.voicedictation

import android.Manifest.permission.RECORD_AUDIO
import android.app.Activity
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager.PERMISSION_GRANTED
import android.net.Uri
import android.os.Bundle
import android.provider.Settings
import android.view.View
import android.view.inputmethod.InputMethodManager
import android.widget.AdapterView
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.CheckBox
import android.widget.EditText
import android.widget.Spinner
import android.widget.Toast

/** Setup: permissions, both modes and the languages. Recognition can be tried out here as well. */
class MainActivity : Activity() {
    private lateinit var dictation: Dictation

    override fun attachBaseContext(base: Context) = super.attachBaseContext(UiLang.wrap(base))

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.main)
        findViewById<Button>(R.id.allow_mic).setOnClickListener { requestPermissions(arrayOf(RECORD_AUDIO), 0) }
        findViewById<Button>(R.id.enable_voice).setOnClickListener {
            startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
        }
        findViewById<Button>(R.id.enable_floating).setOnClickListener {
            startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))
        }
        val prefs = Prefs(this)
        choose(R.id.language, Prefs.LANGS + (Prefs.AUTO to getString(R.string.auto)), prefs.lang) { prefs.lang = it }
        choose(R.id.ui_language, listOf("" to getString(R.string.system_language)) + UiLang.LANGS, prefs.uiLang) {
            prefs.uiLang = it
            recreate()
        }
        check(R.id.trailing_space, prefs.trailingSpace) { prefs.trailingSpace = it }
        check(R.id.clipboard, prefs.clipboard) { prefs.clipboard = it }
        if (!FloatingButton.CAN_TYPE) findViewById<View>(R.id.clipboard).visibility = View.GONE

        val button = findViewById<MicButton>(R.id.mic)
        val text = findViewById<EditText>(R.id.text)
        dictation = Dictation(this) { state ->
            button.state = state
            if (state is Dictation.State.Done) text.setText(state.text)
            if (state is Dictation.State.Failed) Toast.makeText(this, state.message, Toast.LENGTH_LONG).show()
        }
        button.setOnClickListener { dictation.toggle() }
    }

    override fun onResume() {
        super.onResume()
        refresh()
    }

    override fun onStop() {
        dictation.cancel()
        super.onStop()
    }

    override fun onRequestPermissionsResult(code: Int, permissions: Array<out String>, results: IntArray) {
        // After two refusals Android stops asking, so the app settings are the only way left.
        if (results.firstOrNull() != PERMISSION_GRANTED && !shouldShowRequestPermissionRationale(RECORD_AUDIO)) {
            startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)))
        }
        refresh()
    }

    private fun refresh() {
        val services = Settings.Secure.getString(contentResolver, Settings.Secure.ENABLED_ACCESSIBILITY_SERVICES)
        val floating = ComponentName(this, FloatingButton::class.java)
        val on = services.orEmpty().split(':').any { ComponentName.unflattenFromString(it) == floating }
        val voice = getSystemService(InputMethodManager::class.java).enabledInputMethodList.any { it.packageName == packageName }
        mark(R.id.allow_mic, checkSelfPermission(RECORD_AUDIO) == PERMISSION_GRANTED, R.string.allow)
        mark(R.id.enable_voice, voice, R.string.enable)
        mark(R.id.enable_floating, on, R.string.enable)
    }

    /** An enabled mode can be opened and turned off, but a granted permission is not revoked here. */
    private fun mark(id: Int, on: Boolean, action: Int) {
        val button = findViewById<Button>(id)
        button.setText(if (on) R.string.enabled else action)
        button.isEnabled = !on || id != R.id.allow_mic
    }

    private fun check(id: Int, on: Boolean, onChange: (Boolean) -> Unit) = findViewById<CheckBox>(id).run {
        isChecked = on
        setOnCheckedChangeListener { _, checked -> onChange(checked) }
    }

    /** Fills a list with [items], code to name. [onChange] receives the code of a newly chosen one. */
    private fun choose(id: Int, items: List<Pair<String, String>>, selected: String, onChange: (String) -> Unit) {
        val spinner = findViewById<Spinner>(id)
        var current = items.indexOfFirst { it.first == selected }.coerceAtLeast(0)
        spinner.adapter = ArrayAdapter(this, android.R.layout.simple_spinner_dropdown_item, items.map { it.second })
        spinner.setSelection(current)
        spinner.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(parent: AdapterView<*>, view: View?, position: Int, id: Long) {
                if (position == current) return // Android also reports the initial selection
                current = position
                onChange(items[position].first)
            }

            override fun onNothingSelected(parent: AdapterView<*>) = Unit
        }
    }
}
