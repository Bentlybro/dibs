package local.dibs.ui.card

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import local.dibs.data.Link
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.CardDetail
import local.dibs.data.shapes.Changes
import local.dibs.data.shapes.Log
import local.dibs.data.shapes.Status
import local.dibs.ui.Model
import local.dibs.ui.board.LineCounts
import local.dibs.ui.look.Faint
import local.dibs.ui.look.IconPress
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Pill
import local.dibs.ui.look.loaded

private enum class Tab(val title: String) { Progress("Progress"), Task("Task"), Log("Log"), Changes("Changes") }

/** One card. In half a screen it closes with a cross, else you go back. */
@Composable
fun CardPane(model: Model, board: Board, id: Long, inHalf: Boolean) {
    val look by model.hub.look.collectAsStateWithLifecycle()
    val link by model.hub.link.collectAsStateWithLifecycle()
    // Asked again whenever the board changes.
    val fresh = arrayOf<Any?>(look?.rev, link == Link.Online)
    val loaded by loaded<CardDetail>(model.hub, "/card/$id", *fresh)
    val card = loaded.it
    val title = card?.title ?: board.projectOf(id)?.cards?.find { it.id == id }?.title.orEmpty()
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().padding(4.dp)) {
            if (!inHalf) IconPress(Icons.Back, "Back") { model.openCard(null) }
            Text(title, Modifier.weight(1f).padding(horizontal = 8.dp, vertical = 9.dp), style = MaterialTheme.typography.titleLarge)
            if (inHalf) {
                val name = if (model.wide) "Back beside the board" else "Fill the screen"
                IconPress(if (model.wide) Icons.Shrink else Icons.Grow, name, tint = Ink.faint) { model.wide = !model.wide }
                IconPress(Icons.Close, "Close") { model.openCard(null) }
            }
        }
        loaded.problem?.let { Text(it, Modifier.padding(horizontal = 14.dp), Ink.amber, style = MaterialTheme.typography.bodySmall) }
        if (card != null) Details(model, board, card, fresh, Modifier.weight(1f))
    }
}

@Composable
private fun Details(model: Model, board: Board, card: CardDetail, fresh: Array<Any?>, modifier: Modifier) {
    val waiting = card.status == Status.IDEA || card.status == Status.TODO
    // What you picked. Until then it follows the card.
    var picked by rememberSaveable(card.id) { mutableStateOf<Tab?>(null) }
    val tab = picked ?: if (waiting) Tab.Task else Tab.Progress
    var all by remember(card.id) { mutableStateOf(false) }
    val log = if (tab == Tab.Log) loaded<Log>(model.hub, "/card/${card.id}/log?all=$all", *fresh).value else null
    val changes = if (tab == Tab.Changes) loaded<Changes>(model.hub, "/card/${card.id}/changes", card.updated).value else null
    LazyColumn(modifier.fillMaxWidth(), contentPadding = PaddingValues(start = 12.dp, end = 12.dp, bottom = 20.dp)) {
        item(key = "about") { About(card) }
        item(key = "respond") {
            when (card.status) {
                Status.NEEDS_YOU -> if (card.tryOut) TryOut(model, card) else YourTurn(model, card)
                Status.DOING -> Doing(model, card)
                else -> Buttons(model, card)
            }
        }
        item(key = "tabs") {
            Row(Modifier.padding(top = 12.dp, bottom = 8.dp), Arrangement.spacedBy(6.dp)) {
                for (t in Tab.entries) if (shows(t, board, card)) Pill(t.title, t == tab) { picked = t }
            }
        }
        when (tab) {
            Tab.Progress -> story(card)
            Tab.Task -> item(key = "task") { Task(model, card) }
            Tab.Log -> log(model, card.id, log) { all = true }
            Tab.Changes -> changes(changes)
        }
    }
}

private fun shows(tab: Tab, board: Board, card: CardDetail) = when (tab) {
    Tab.Log -> board.canDoMore
    Tab.Changes -> card.hasChanges
    else -> true
}

@Composable
private fun About(card: CardDetail) = Row(Modifier.padding(start = 2.dp, bottom = 10.dp), Arrangement.spacedBy(9.dp)) {
    Faint("#${card.id}")
    card.branch?.let { Faint(it, Modifier.weight(1f, fill = false), lines = 1) }
    if (card.after.isNotEmpty()) Faint("waits for ${card.after.joinToString { "#$it" }}")
    LineCounts(card.added, card.removed)
}
