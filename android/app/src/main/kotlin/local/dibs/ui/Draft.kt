package local.dibs.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import java.io.File

/** Something you are writing. The words are kept as you type. */
class Draft(private val name: String, load: (String) -> String, private val keep: (String, String) -> Unit) {
    var text by mutableStateOf(load(name))
        private set
    val pictures = mutableStateListOf<String>()
    val isEmpty get() = text.isBlank() && pictures.isEmpty()

    fun write(new: String) {
        text = new
        keep(name, new)
    }

    fun add(words: String) = write(if (text.isBlank()) words else text.trimEnd() + " " + words)

    fun remove(picture: String) {
        pictures -= picture
        File(picture).delete()
    }

    /** Hand it over and start afresh. */
    fun take(): Pair<String, List<String>> = (text.trim() to pictures.toList()).also {
        write("")
        pictures.clear()
    }
}
