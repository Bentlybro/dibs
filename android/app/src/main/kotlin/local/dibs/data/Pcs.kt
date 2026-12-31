package local.dibs.data

import android.content.Context
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import local.dibs.data.shapes.Board

/** The PCs this phone is paired with. Each has its own board and its own outbox. */
class Pcs(private val context: Context, private val vault: Vault) {
    /** The first one is always there, paired or not. */
    private val slots = mutableListOf<Hub>()
    private val users = mutableSetOf<Any>()

    /** Only the paired ones. */
    val all: StateFlow<List<Hub>> field = MutableStateFlow(emptyList())

    /** Told about every change on any of them. */
    var onNews: (Hub, Board?, Board) -> Unit = { _, _, _ -> }

    init {
        (listOf("") + vault.otherPcs).forEach(::add)
        count()
    }

    /** What to show when you haven't picked one. */
    val first get() = all.value.firstOrNull() ?: slots.first()

    fun find(id: String?) = all.value.find { it.id == id }

    private fun add(id: String): Hub {
        val hub = Hub(context, if (id.isEmpty()) vault else Vault(context, "dibs-$id"), id)
        hub.onNews = { before, after -> onNews(hub, before, after) }
        hub.onPaired = ::count
        slots += hub
        return hub
    }

    private fun count() {
        all.value = slots.filter { it.link.value != Link.Unpaired }
    }

    /** The one you scanned before keeps its place, and so does what you wrote for it. */
    suspend fun pair(invite: Invite, name: String): Hub {
        val pc = Wire.pair(invite, name)
        return synchronized(this) {
            val hub = slots.find { it.vault.cert == pc.cert }
                ?: slots.first().takeIf { it.link.value == Link.Unpaired }
                ?: add(pc.cert.take(12)).also { new ->
                    vault.otherPcs += new.id
                    users.forEach(new::hold)
                }
            hub.adopt(pc)
            hub
        }
    }

    @Synchronized
    fun hold(user: Any) {
        users += user
        slots.forEach { it.hold(user) }
    }

    @Synchronized
    fun release(user: Any) {
        users -= user
        slots.forEach { it.release(user) }
    }
}
