package local.dibs.data

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import java.io.File
import java.io.IOException
import java.util.UUID
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.JsonObject
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Look
import local.dibs.data.shapes.Now
import local.dibs.data.shapes.json

enum class Link { Unpaired, Connecting, Online, Offline }

/** Keeps the phone's copy of one PC's board fresh, for the screen and for alerts. */
class Hub(context: Context, val vault: Vault, val id: String) {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
    private val nudge = Channel<Unit>(Channel.CONFLATED)
    private val users = mutableSetOf<Any>()
    private var job: Job? = null
    private var wire: Wire? = vault.pc?.let(::Wire)

    val outbox = Outbox(File(context.filesDir, if (id.isEmpty()) "outbox.json" else "outbox-$id.json"))
    val look: StateFlow<Look?> field = MutableStateFlow(vault.look)
    val link: StateFlow<Link> field = MutableStateFlow(if (wire == null) Link.Unpaired else Link.Connecting)

    /** What everyone is doing, while someone is looking. */
    val now: StateFlow<Now> field = MutableStateFlow(Now())

    /** Told about every change: the board before and after. */
    var onNews: (Board?, Board) -> Unit = { _, _ -> }

    /** Told when it is paired, or no longer. */
    var onPaired: () -> Unit = {}

    init {
        val net = context.getSystemService(ConnectivityManager::class.java)
        net.registerDefaultNetworkCallback(object : ConnectivityManager.NetworkCallback() {
            override fun onAvailable(network: Network) {
                nudge.trySend(Unit)
            }
        })
    }

    /** Stay connected for as long as anyone needs it. */
    @Synchronized
    fun hold(user: Any) {
        users += user
        nudge.trySend(Unit)
        if (job?.isActive != true) job = scope.launch { follow() }
    }

    @Synchronized
    fun release(user: Any) {
        users -= user
        if (users.isEmpty()) job?.cancel()
    }

    @Synchronized
    private fun restart(pc: Pc?) {
        job?.cancel()
        vault.pc = pc
        wire = pc?.let(::Wire)
        link.value = if (pc == null) Link.Unpaired else Link.Connecting
        if (users.isNotEmpty()) job = scope.launch { follow() }
        onPaired()
    }

    fun adopt(pc: Pc) {
        val old = vault.cert
        if (old != null && old != pc.cert) {
            outbox.holdAll("You wrote this for another PC.")
        }
        forgetBoard()
        restart(pc)
    }

    fun unpair() {
        forgetBoard()
        restart(null)
    }

    private fun forgetBoard() {
        vault.look = null
        look.value = null
    }

    /** Your words: they get there, now or later. */
    fun say(act: JsonObject, text: String, pictures: List<String> = emptyList()) {
        outbox.add(Letter(UUID.randomUUID().toString(), act, text, pictures))
        flush()
    }

    fun retry(id: String) {
        outbox.retry(id)
        flush()
    }

    private fun flush() {
        val wire = wire ?: return
        scope.launch {
            // If it doesn't get through, `follow` sends it once connected.
            val sent = runCatching { outbox.send(wire) }
            if (sent.isSuccess) return@launch
            nudge.trySend(Unit)
        }
    }

    /** A button: works now or not at all, so nothing surprising happens later. */
    suspend fun press(act: JsonObject) = connected().act(act)

    /** Something to show that isn't part of the board. */
    suspend fun ask(path: String): String = connected().ask(path)

    suspend fun fetch(path: String, into: File, progress: (Float) -> Unit = {}) = connected().fetch(path, into, progress)

    /** Run this only while you're looking: it changes every few seconds. */
    suspend fun followNow() {
        try {
            while (true) {
                try {
                    now.value = json.decodeFromString(ask("/now?wait=50&have=${now.value.rev}"))
                    delay(700)
                } catch (e: Refused) {
                    delay(5000)
                } catch (e: IOException) {
                    delay(5000)
                }
            }
        } finally {
            now.value = Now()
        }
    }

    private fun connected() = wire ?: throw IOException("This phone isn't paired yet.")

    private suspend fun follow() {
        val wire = wire ?: return
        var failures = 0
        while (true) {
            try {
                // The first answer comes at once, so the screen knows we're connected.
                val first = link.value != Link.Online
                val next = wire.look(look.value?.rev.orEmpty(), if (first) 0 else 50)
                failures = 0
                link.value = Link.Online
                take(next)
                outbox.send(wire)
            } catch (e: Refused) {
                if (e.code == 401) return forgotten()
                pause(++failures)
            } catch (e: IOException) {
                pause(++failures)
            } catch (e: SerializationException) {
                pause(++failures)
            }
        }
    }

    /** The PC no longer knows this phone. */
    @Synchronized
    private fun forgotten() {
        vault.pc = null
        wire = null
        link.value = Link.Unpaired
        onPaired()
    }

    private fun take(next: Look) {
        val before = look.value
        if (next.rev == before?.rev) return
        vault.look = next
        look.value = next
        learn(next.board.addresses)
        onNews(before?.board, next.board)
    }

    private fun learn(addresses: List<String>) {
        val pc = vault.pc ?: return
        val more = pc.alsoAt(addresses)
        if (more == pc) return
        vault.pc = more
        wire?.pc = more
    }

    /** Wait longer after each failure, to spare the battery. A new network or opening the app cuts it short. */
    private suspend fun pause(failures: Int) {
        link.value = Link.Offline
        nudge.tryReceive()
        val seconds = listOf(2L, 5, 15, 60, 300)[(failures - 1).coerceAtMost(4)]
        withTimeoutOrNull(seconds * 1000) { nudge.receive() }
    }
}
