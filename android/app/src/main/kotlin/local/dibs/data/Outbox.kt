package local.dibs.data

import java.io.File
import java.io.IOException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonObject
import local.dibs.data.shapes.json

/** Your words on their way to the PC. They stay here until it has them. */
@Serializable
data class Letter(
    val id: String,
    val act: JsonObject,
    val text: String,
    val pictures: List<String> = emptyList(),
    /** Why the PC turned it down. It waits for you to decide. */
    val problem: String = "",
)

class Outbox(private val file: File) {
    private val state = MutableStateFlow(read())
    val letters: StateFlow<List<Letter>> = state
    private val sending = Mutex()

    @Synchronized
    private fun change(edit: (List<Letter>) -> List<Letter>) {
        state.update(edit)
        val next = File(file.path + ".new")
        next.writeText(json.encodeToString(state.value))
        if (!next.renameTo(file)) throw IOException("Could not save what you wrote.")
    }

    fun add(letter: Letter) = change { it + letter }

    fun drop(id: String) {
        val letter = state.value.find { it.id == id }
        change { all -> all.filter { it.id != id } }
        letter?.pictures?.forEach { File(it).delete() }
    }

    fun retry(id: String) = change { all -> all.map { if (it.id == id) it.copy(problem = "") else it } }

    /** Another PC has other projects, so ask before sending these there. */
    fun holdAll(why: String) = change { all -> all.map { it.copy(problem = why) } }

    /** Send everything in order. Stops at the first one that can't get through. */
    suspend fun send(wire: Wire) = sending.withLock {
        for (letter in state.value.filter { it.problem.isEmpty() }) {
            try {
                val names = letter.pictures.map { wire.picture(File(it)) }
                wire.act(if (names.isEmpty()) letter.act else Acts.withPictures(letter.act, names))
                drop(letter.id)
            } catch (e: Refused) {
                if (e.code == 401) throw e
                change { all -> all.map { if (it.id == letter.id) it.copy(problem = e.message.orEmpty()) else it } }
            }
        }
    }

    private fun read(): List<Letter> = runCatching { json.decodeFromString<List<Letter>>(file.readText()) }.getOrDefault(emptyList())
}
