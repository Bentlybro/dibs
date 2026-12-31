package local.dibs.data.shapes

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

object Status {
    const val IDEA = "idea"
    const val TODO = "todo"
    const val DOING = "doing"
    const val NEEDS_YOU = "needs_you"
    const val DONE = "done"
    const val ARCHIVED = "archived"

    /** The columns, left to right. */
    val columns = listOf(IDEA, TODO, DOING, NEEDS_YOU, DONE)

    fun name(status: String) = when (status) {
        IDEA -> "Ideas"
        TODO -> "Todo"
        DOING -> "Doing"
        NEEDS_YOU -> "Needs you"
        else -> "Done"
    }
}

@Serializable
data class Card(
    val id: Long,
    val title: String,
    val status: String,
    val state: String,
    val note: String,
    val live: Boolean,
    val after: List<Long>,
    /** It comes after an idea, which workers never take. */
    val stuck: Boolean = false,
    val first: Boolean = false,
    val updated: Long,
    val added: Int = 0,
    val removed: Int = 0,
) {
    /** You can move or archive it yourself. */
    val canPick get() = status == Status.IDEA || status == Status.TODO || status == Status.DONE
}

@Serializable
data class CardDetail(
    val id: Long,
    val project: Long,
    val title: String,
    val status: String,
    val state: String,
    val reason: String? = null,
    val live: Boolean = false,
    val running: Boolean = true,
    val updated: Long = 0,
    val body: String,
    val background: String = "",
    val said: String = "",
    val rough: Boolean = false,
    @SerialName("done_when") val doneWhen: String,
    val uses: List<String> = emptyList(),
    val guides: List<String> = emptyList(),
    val branch: String? = null,
    val after: List<Long> = emptyList(),
    val summary: String,
    @SerialName("check_notes") val checkNotes: String,
    @SerialName("merge_problem") val mergeProblem: String,
    @SerialName("can_accept") val canAccept: Boolean,
    /** For you to try yourself. */
    @SerialName("try_out") val tryOut: Boolean = false,
    @SerialName("has_changes") val hasChanges: Boolean = false,
    val held: Boolean,
    val pictures: Int,
    val added: Int,
    val removed: Int,
    val story: List<Event>,
)

@Serializable
data class Event(val id: Long, val ts: Long, val kind: String, val title: String, val body: String)

@Serializable
data class Changes(val lines: List<String>, val cut: Int)

@Serializable
data class Log(val earlier: Int, val lines: List<LogLine>)

@Serializable
data class LogLine(val id: Long, val ts: Long, val kind: String, val title: String, val text: String, val failed: Boolean)

@Serializable
data class LogStep(@SerialName("went_in") val wentIn: String, @SerialName("came_out") val cameOut: String? = null)
