package local.dibs.ui.pages

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CheckboxDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.Acts
import local.dibs.data.shapes.Earlier
import local.dibs.data.shapes.OtherChat
import local.dibs.data.shapes.Project
import local.dibs.data.shapes.Session
import local.dibs.ui.Model
import local.dibs.ui.look.Confirm
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Pills
import local.dibs.ui.look.Press
import local.dibs.ui.look.ago
import local.dibs.ui.look.loaded

/** Bring an earlier chat to the board: carry on a Claude session, or let the planner read one. */
@Composable
fun EarlierChats(model: Model, p: Project) {
    val loaded by loaded<Earlier>(model.hub, "/project/${p.id}/earlier")
    var reading by remember { mutableStateOf<Boolean?>(null) }
    var search by remember { mutableStateOf("") }
    var ticked by remember { mutableStateOf(emptySet<String>()) }
    var carryOn by remember { mutableStateOf<Session?>(null) }
    val all = loaded.it
    val others = reading ?: (all != null && all.claude.isEmpty() && all.others.any { it.near })
    PageFrame("Earlier chats", { model.page = null }) {
        if (all == null) return@PageFrame Faint(loaded.problem ?: "Looking through your chats...", Modifier.padding(8.dp))
        Pills(listOf(false to "Claude in this folder", true to "Codex and others"), others) { reading = it }
        if (others) Field(search, "Search your older chats") { search = it }
        LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            if (others) {
                item { Faint("Tick the ones about this project. The planner reads what was said and tells you where things were left.") }
                all.problem?.let { item { Text(it, color = Ink.amber, style = MaterialTheme.typography.bodySmall) } }
                others(all.others.filter { search.trim().lowercase() in "${it.title} ${it.place}".lowercase() }, ticked) {
                    ticked = if (it in ticked) ticked - it else ticked + it
                }
            } else {
                item { Faint("Carry one on as the planner here. It works on a copy, so the original stays as it was.") }
                if (all.claude.isEmpty()) item { Faint("There are none yet.") }
                items(all.claude, { it.id }) { s -> Entry(s.title, ago(s.lastUsed)) { Press("Carry on") { carryOn = s } } }
            }
        }
        if (others) {
            Press("Give to the planner", Modifier.fillMaxWidth().padding(bottom = 8.dp), Ink.blue, Icons.Send, ticked.isNotEmpty()) {
                model.press(Acts.giveChats(p.id, ticked)) {
                    model.toast = "The planner gets them as soon as they're read"
                    toChat(model)
                }
            }
        }
    }
    carryOn?.let { s ->
        Confirm("Carry on here?", "\"${s.title}\" becomes the planner. This clears the planner chat that is here now.", "Carry on", { carryOn = null }) {
            model.press(Acts.continueSession(p.id, s.id)) { toChat(model) }
        }
    }
}

private fun toChat(model: Model) {
    model.page = null
    model.openCard(null)
    model.chat = true
}

private fun LazyListScope.others(list: List<OtherChat>, ticked: Set<String>, tick: (String) -> Unit) {
    if (list.isEmpty()) item { Faint("Nothing found.") }
    // Those that look like this project are first in the list already.
    for ((near, chats) in list.groupBy { it.near }) {
        item(key = "near $near") { Faint(if (near) "Probably about this project" else "Everything else, newest first", Modifier.padding(top = 8.dp)) }
        items(chats, { it.id }) { c ->
            Entry(c.title, "${c.source}, ${ago(c.lastUsed)}, in ${c.place}", c.id in ticked, { tick(c.id) }) {
                Checkbox(c.id in ticked, null, colors = CheckboxDefaults.colors(checkedColor = Ink.blue, uncheckedColor = Ink.faint, checkmarkColor = Ink.onColor))
            }
        }
    }
}
