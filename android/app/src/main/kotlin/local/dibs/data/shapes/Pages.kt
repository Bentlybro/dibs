package local.dibs.data.shapes

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class Option(val key: String, val name: String)

@Serializable
data class ProjectSettings(
    @SerialName("auto_accept") val autoAccept: Boolean,
    val mode: String,
    @SerialName("can_copy") val canCopy: Boolean,
    val workers: Int,
    val model: String,
    val effort: String,
    val notes: String,
    val branch: String,
    val docs: String,
    val game: String,
    @SerialName("pause_at") val pauseAt: Int,
    val models: List<Option>,
    val efforts: List<Option>,
) {
    /** Every card has its own copy, so several can be worked on at once. */
    val copies get() = mode == COPIES

    companion object {
        const val COPIES = "worktree"
        const val SHARED = "shared"
    }
}

/** A Claude session that the planner can carry on. */
@Serializable
data class Session(val id: String, val title: String, @SerialName("last_used") val lastUsed: Long)

/** A chat it can only read. */
@Serializable
data class OtherChat(
    val id: String,
    val title: String,
    val source: String,
    val place: String,
    @SerialName("last_used") val lastUsed: Long,
    val near: Boolean,
)

@Serializable
data class Earlier(val claude: List<Session>, val others: List<OtherChat>, val problem: String? = null)

@Serializable
data class Folder(val name: String, val path: String)

@Serializable
data class Inside(val at: String, val up: String? = null, val folders: List<Folder>)

@Serializable
data class UsedFolder(val name: String, val path: String, @SerialName("last_used") val lastUsed: Long, val added: Boolean)

@Serializable
data class World(val name: String, val path: String, @SerialName("last_used") val lastUsed: Long? = null)

@Serializable
data class DreamportChoices(val games: List<Folder>, val worlds: List<World>)

@Serializable
data class DreamportPlan(
    val name: String,
    val game: String? = null,
    val folder: String? = null,
    val existing: Boolean,
    val docs: String? = null,
    val sessions: List<Session>,
)
