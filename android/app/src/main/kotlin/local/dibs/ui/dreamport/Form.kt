package local.dibs.ui.dreamport

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.Acts
import local.dibs.data.shapes.DreamportPlan
import local.dibs.data.shapes.Session
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press
import local.dibs.ui.look.ago
import local.dibs.ui.pages.Ask
import local.dibs.ui.pages.Entry
import local.dibs.ui.pages.Field
import local.dibs.ui.pages.FolderPicker
import local.dibs.ui.pages.PageFrame
import local.dibs.ui.pages.Place
import local.dibs.ui.pages.Scrolling

/** Everything is filled in already; change what is wrong. */
@Composable
fun Form(model: Model, plan: DreamportPlan, back: () -> Unit, changeGame: () -> Unit, changeFolder: () -> Unit) {
    var name by remember(plan) { mutableStateOf(plan.name) }
    var docs by remember(plan) { mutableStateOf(plan.docs) }
    var session by remember(plan) { mutableStateOf(plan.sessions.firstOrNull()?.id) }
    var extra by remember { mutableStateOf("") }
    var picking by remember { mutableStateOf(false) }
    if (picking) {
        return FolderPicker(model, "Pick your Dreamport docs", docs.orEmpty(), { picking = false }) {
            docs = it
            picking = false
        }
    }
    PageFrame(if (plan.existing) "Bring in a Dreamport" else "New Dreamport", back) {
        Scrolling {
            Ask("Name")
            Field(name, "What to call it") { name = it }
            Ask("The game")
            Place(plan.game, pick = changeGame)
            Ask("The project")
            val what = if (plan.existing) "You already have this one. Nothing in it is replaced." else "A new folder. The first worker sets up Unity and the SDK in it."
            Place(plan.folder, if (plan.folder != null) what else "", pick = changeFolder)
            if (plan.existing && plan.sessions.isNotEmpty()) Sessions(plan.sessions, session) { session = it }
            Ask("Your own docs")
            Place(docs) { picking = true }
            if (docs == null) Faint("Optional. Somnium's official guide is always used.")
            Ask("Anything special about this one?")
            Field(extra, "Optional. For example: start with the first level, co-op matters most.", 2) { extra = it }
            Faint("Older chats from Codex go to the planner afterwards, under Earlier chats.")
        }
        val (game, folder) = plan.game to plan.folder
        val ready = name.isNotBlank() && game != null && folder != null
        Press(if (plan.existing) "Bring it in" else "Plan this Dreamport", Modifier.fillMaxWidth(), Ink.blue, Icons.Send, ready) {
            if (game == null || folder == null) return@Press
            model.press(Acts.startDreamport(name, game, folder, docs.orEmpty(), extra, session)) {
                model.page = null
                model.openProject(null)
                model.toast = "The planner is on it"
            }
        }
        Faint("The planner files the cards. Workers wait until you press Start.", Modifier.padding(start = 8.dp, bottom = 8.dp))
    }
}

/** Which Claude session a project you bring in carries on with. */
@Composable
private fun Sessions(all: List<Session>, now: String?, pick: (String?) -> Unit) {
    var open by remember { mutableStateOf(false) }
    Ask("Carry on with this Claude session")
    val shown = if (open) all else all.filter { it.id == now }
    for (s in shown) {
        Entry(s.title, ago(s.lastUsed), open && s.id == now, {
            if (open) pick(s.id)
            open = !open
        })
    }
    if (open || now == null) {
        Entry("None, start fresh", "", open && now == null, {
            if (open) pick(null)
            open = !open
        })
    }
    Faint(if (now != null) "It becomes the planner here and remembers that chat, on a copy." else "A new planner looks at the project with fresh eyes.")
}
