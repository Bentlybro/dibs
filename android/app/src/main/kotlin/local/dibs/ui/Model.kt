package local.dibs.ui

import android.app.Application
import android.net.Uri
import android.os.Build
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import java.io.IOException
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject
import local.dibs.data.Acts
import local.dibs.data.Away
import local.dibs.data.shapes.Board
import local.dibs.data.Hub
import local.dibs.data.Invite
import local.dibs.data.Link
import local.dibs.data.Refused
import local.dibs.data.Vault
import local.dibs.data.keepPicture
import local.dibs.dibs
import local.dibs.ui.look.unixNow
import local.dibs.ui.pictures.Shots
import local.dibs.watch.WatchService

private const val KEPT = "Kept here. It goes to your PC as soon as it can."

/** What the screen shows. It outlives folding and unfolding. */
class Model(app: Application) : AndroidViewModel(app) {
    val pcs = app.dibs.pcs
    private val vault = app.dibs.vault

    /** The PC on screen. */
    var hub by mutableStateOf(pcs.find(vault.lastPc) ?: pcs.first)
        private set

    /** Null means all projects. */
    var project by mutableStateOf<Long?>(null)
        private set
    var card by mutableStateOf<Long?>(null)
        private set
    /** The planner is open: instead of the cards, or beside them. */
    var chat by mutableStateOf(false)

    /** The open card fills the whole inside screen. */
    var wide by mutableStateOf(false)
    var page by mutableStateOf<Page?>(null)

    /** A picture from the PC, as big as the screen. */
    var viewing by mutableStateOf<String?>(null)

    /** Cards you picked to move or archive together. */
    var picked by mutableStateOf(emptySet<Long>())
    var away by mutableStateOf<Away?>(null)
    var shots by mutableStateOf(Shots(app, hub))
        private set
    val updates = app.dibs.updates

    /** Columns you folded away yourself. */
    var folded by mutableStateOf(vault.folded)
        private set
    var pairing by mutableStateOf(false)
        private set
    var watching by mutableStateOf(vault.watching)
        private set

    /** A short message at the bottom, until it fades. */
    var toast by mutableStateOf<String?>(null)

    /** The box at the bottom, and the reply box of the open card. */
    val box = draft("box")
    var reply by mutableStateOf(Draft("none", { "" }, { _, _ -> }))
        private set
    fun draft(name: String, vault: Vault = this.vault) = Draft(name, vault::words, vault::keepWords)

    private var lastProject by mutableLongStateOf(hub.vault.lastProject)

    private val online get() = hub.link.value == Link.Online

    /** Where the box sends to: the open project, or the last one you used. */
    fun target(board: Board): Long? = board.project(project)?.id ?: board.project(lastProject)?.id ?: board.projects.firstOrNull()?.id

    fun aim(id: Long) {
        lastProject = id
        hub.vault.lastProject = id
    }

    /** Look at another PC. */
    fun show(to: Hub) {
        if (to == hub) return
        openProject(null)
        page = null
        away = null
        viewing = null
        hub = to
        shots = Shots(getApplication(), to)
        lastProject = to.vault.lastProject
        vault.lastPc = to.id
    }

    /** All projects, on a PC where something waits for you. */
    fun showWaiting() {
        val waits = { h: Hub -> h.look.value?.board?.projects.orEmpty().any { it.calls > 0 } }
        if (!waits(hub)) pcs.all.value.find(waits)?.let(::show)
        openProject(null)
    }

    /** The PC on screen was disconnected, here or over there. */
    fun settle(paired: List<Hub>) {
        if (hub !in paired) paired.firstOrNull()?.let(::show)
    }

    fun openProject(id: Long?) {
        project = id
        card = null
        picked = emptySet()
        if (id == null) chat = false else aim(id)
    }

    fun openCard(id: Long?) {
        if (id != null && id != card) reply = draft("reply $id", hub.vault)
        card = id
        if (id == null) wide = false
    }

    /** Also when it's in a project you don't have open. */
    fun openCard(board: Board, id: Long) {
        val at = board.projectOf(id) ?: return run { toast = "#$id isn't on the board any more." }
        if (project != at.id) openProject(at.id)
        openCard(id)
    }

    fun pick(id: Long) {
        picked = if (id in picked) picked - id else picked + id
    }

    fun movePicked(to: String) {
        press(Acts.moveTogether(picked, to))
        picked = emptySet()
    }

    fun fold(status: String) {
        folded = if (status in folded) folded - status else folded + status
        vault.folded = folded
    }

    /** You opened the app: sum up what you missed, once the board is fresh. */
    fun arrived(board: Board) {
        val left = leftAt.also { leftAt = 0 }
        away = Away.since(left, unixNow(), board) ?: away
    }

    private var leftAt = vault.lastHere

    fun returned() {
        leftAt = vault.lastHere
    }

    fun left() {
        vault.lastHere = unixNow()
    }

    fun update() {
        viewModelScope.launch { updates.run(hub) }
    }

    fun send(board: Board, toPlanner: Boolean) {
        val to = target(board) ?: return
        val (text, pictures) = box.take()
        hub.say(if (toPlanner) Acts.tell(to, text) else Acts.idea(to, text), text, pictures)
        aim(to)
        if (toPlanner) {
            project = to
            card = null
            chat = true
        } else {
            toast = if (online) "Saved in Ideas" else KEPT
        }
    }

    fun answer(id: Long) {
        val (text, pictures) = reply.take()
        hub.say(Acts.reply(id, text), text, pictures)
        toast = if (online) "Sent" else KEPT
        card = null
    }

    fun answerQuestion(id: Long, text: String) {
        hub.say(Acts.answer(id, text), text)
        toast = if (online) "The planner has it" else KEPT
    }

    /** `after` runs also when it failed. */
    fun press(act: JsonObject, after: () -> Unit = {}, done: () -> Unit = {}) = attempt(after) {
        hub.press(act)
        done()
    }

    fun attach(draft: Draft, uris: List<Uri>) = viewModelScope.launch {
        for (uri in uris) {
            runCatching { keepPicture(getApplication(), uri) }
                .onSuccess { draft.pictures += it }
                .onFailure { toast = "That picture didn't open." }
        }
    }

    fun pair(text: String) {
        val invite = Invite.parse(text)
        if (invite == null) {
            toast = "That isn't a dibs code. It's under Phone in dibs on your PC."
            return
        }
        pairing = true
        attempt(after = { pairing = false }) {
            show(pcs.pair(invite, Build.MODEL))
            page = null
        }
    }

    fun unpair(from: Hub) {
        from.unpair()
        if (pcs.all.value.isNotEmpty()) return
        watch(false)
        openProject(null)
        page = null
    }

    fun watch(on: Boolean) {
        watching = on
        vault.watching = on
        WatchService.set(getApplication(), on)
    }

    private fun attempt(after: () -> Unit = {}, what: suspend () -> Unit) = viewModelScope.launch {
        try {
            what()
        } catch (e: Refused) {
            toast = e.message
        } catch (e: IOException) {
            toast = "Can't reach your PC right now."
        } finally {
            after()
        }
    }
}
