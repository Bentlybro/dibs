package local.dibs.data

import android.content.Context
import androidx.core.content.edit
import local.dibs.data.shapes.Look
import local.dibs.data.shapes.json

/** Small things to remember, in the app's own private storage. */
class Vault(context: Context, name: String = "dibs") {
    private val prefs = context.getSharedPreferences(name, Context.MODE_PRIVATE)

    var pc: Pc?
        get() = prefs.getString("pc", null)?.let { runCatching { json.decodeFromString<Pc>(it) }.getOrNull() }
        set(value) = prefs.edit {
            putString("pc", value?.let { json.encodeToString(it) })
            if (value != null) putString("cert", value.cert)
        }

    /** Which PC this was for, also after it was disconnected. */
    val cert: String? get() = pc?.cert ?: prefs.getString("cert", null)

    /** The PCs you added after the first. */
    var otherPcs: List<String>
        get() = prefs.getString("other_pcs", null)?.split(",").orEmpty().filter { it.isNotEmpty() }
        set(value) = prefs.edit { putString("other_pcs", value.joinToString(",")) }

    /** The PC you looked at last. */
    var lastPc: String
        get() = prefs.getString("last_pc", null).orEmpty()
        set(value) = prefs.edit { putString("last_pc", value) }

    var look: Look?
        get() = prefs.getString("look", null)?.let { runCatching { json.decodeFromString<Look>(it) }.getOrNull() }
        set(value) = prefs.edit { putString("look", value?.let { json.encodeToString(it) }) }

    /** Tell me when something needs me, also with the app closed. */
    var watching: Boolean
        get() = prefs.getBoolean("watching", false)
        set(value) = prefs.edit { putBoolean("watching", value) }

    var folded: Set<String>
        get() = prefs.getStringSet("folded", emptySet()).orEmpty()
        set(value) = prefs.edit { putStringSet("folded", value) }

    /** When you last had the app open, in Unix seconds. */
    var lastHere: Long
        get() = prefs.getLong("last_here", 0)
        set(value) = prefs.edit { putLong("last_here", value) }

    var lastProject: Long
        get() = prefs.getLong("last_project", -1)
        set(value) = prefs.edit { putLong("last_project", value) }

    /** Half-written words, so nothing you typed is ever lost. */
    fun words(box: String): String = prefs.getString("words $box", "").orEmpty()

    fun keepWords(box: String, text: String) = prefs.edit {
        if (text.isEmpty()) remove("words $box") else putString("words $box", text)
    }
}
