package local.dibs.data

import java.util.UUID
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

/** Things to ask the PC to do. */
object Acts {
    fun idea(project: Long, text: String) = act("idea", "project" to project, "text" to text)

    fun tell(project: Long, text: String) = act("tell", "project" to project, "text" to text)

    fun reply(card: Long, text: String) = act("reply", "card" to card, "text" to text)

    fun answer(question: Long, text: String) = act("answer", "question" to question, "text" to text)

    fun skip(question: Long, project: Long) = act("skip", "question" to question, "project" to project)

    fun accept(card: Long) = act("accept", "card" to card)

    fun stop(card: Long) = act("stop", "card" to card)

    fun giveBack(card: Long) = act("give_back", "card" to card)

    fun writeUp(card: Long) = act("write_up", "card" to card)

    fun archive(card: Long) = act("archive", "card" to card)

    fun move(card: Long, to: String) = act("move", "card" to card, "to" to to)

    fun moveTogether(cards: Collection<Long>, to: String) = act("move_together", "cards" to cards, "to" to to)

    fun running(project: Long, on: Boolean) = act("running", "project" to project, "on" to on)

    fun stopPlanner(project: Long) = act("stop_planner", "project" to project)

    fun newChat(project: Long) = act("new_chat", "project" to project)

    fun continueSession(project: Long, session: String) = act("continue_session", "project" to project, "session" to session)

    fun giveChats(project: Long, chats: Collection<String>) = act("give_chats", "project" to project, "chats" to chats)

    fun settings(project: Long, vararg changes: Pair<String, Any>) = act("settings", "project" to project, *changes)

    fun addProject(path: String) = act("add_project", "path" to path)

    fun removeProject(project: Long) = act("remove_project", "project" to project)

    fun startDreamport(name: String, game: String, folder: String, docs: String, extra: String, session: String?) = act(
        "start_dreamport",
        "name" to name,
        "game" to game,
        "folder" to folder,
        "docs" to docs,
        "extra" to extra,
        *listOfNotNull(session?.let { "session" to it }).toTypedArray(),
    )

    fun withPictures(act: JsonObject, names: List<String>) = JsonObject(act + ("pictures" to value(names)))

    /** The key makes sending it twice harmless. */
    private fun act(what: String, vararg with: Pair<String, Any>) = JsonObject(
        mapOf("key" to JsonPrimitive(UUID.randomUUID().toString()), "do" to JsonPrimitive(what)) + with.associate { (k, v) -> k to value(v) },
    )

    private fun value(of: Any): JsonElement = when (of) {
        is Number -> JsonPrimitive(of)
        is Boolean -> JsonPrimitive(of)
        is Collection<*> -> JsonArray(of.map { value(it!!) })
        else -> JsonPrimitive("$of")
    }
}
