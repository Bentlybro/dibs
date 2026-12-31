package local.dibs.data.shapes

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

/** What the PC sends. New fields it learns later are ignored, and what an older PC doesn't send has a default. */
val json = Json {
    ignoreUnknownKeys = true
    encodeDefaults = true
    explicitNulls = false
}

@Serializable
data class Look(val rev: String, val board: Board)

@Serializable
data class Board(
    /** What this PC can do. 1 is from before the phone could do nearly everything. */
    val can: Int = 1,
    val pc: String,
    val addresses: List<String>,
    val limits: List<Limit>,
    @SerialName("pause_at") val pauseAt: Int,
    /** Why no new cards are started. */
    val holding: String? = null,
    /** The newest version of this app that the PC has. */
    val app: Int? = null,
    val projects: List<Project>,
) {
    fun project(id: Long?) = projects.find { it.id == id }

    fun projectOf(card: Long) = projects.find { p -> p.cards.any { it.id == card } }

    val canDoMore get() = can >= 2

    /** Somebody is doing something right now. */
    val busy get() = projects.any { p -> p.planner != null || p.cards.any { it.live } }
}

@Serializable
data class Limit(val name: String, val percent: Int, val resets: Long = 0)

@Serializable
data class Project(
    val id: Long,
    val name: String,
    val path: String = "",
    val running: Boolean,
    val planner: String? = null,
    val questions: List<Question> = emptyList(),
    val done: Int? = null,
    val cards: List<Card>,
    val chat: List<Line>,
    @SerialName("more_chat") val moreChat: Boolean = false,
) {
    fun inColumn(status: String): List<Card> {
        val found = cards.filter { it.status == status }
        return if (status == Status.DONE) found.sortedByDescending { it.updated } else found
    }

    /** Done cards that are too old to be sent count too. */
    fun count(status: String) = if (status == Status.DONE && done != null) done else cards.count { it.status == status }

    /** How many things wait for you. */
    val calls get() = questions.size + cards.count { it.status == Status.NEEDS_YOU }

    val working get() = cards.count { it.live }
}

/** Something only you can decide, asked by the planner. */
@Serializable
data class Question(val id: Long, val ts: Long, val text: String, val choices: List<String>)

@Serializable
data class Line(val id: Long, val ts: Long = 0, val who: String, val text: String, val pictures: Int, val sent: Boolean)

/** What everyone is doing this second. */
@Serializable
data class Now(val rev: String = "", val cards: Map<Long, String> = emptyMap(), val planners: Map<Long, String> = emptyMap())
