package local.dibs.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import local.dibs.data.Away
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Project
import local.dibs.ui.board.Waiting
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press
import local.dibs.ui.look.ago
import local.dibs.ui.settings.UpdateNotice

/** Short things to know, above the cards. Usually there are none. */
@Composable
fun Notices(model: Model, board: Board) {
    val letters by model.hub.outbox.letters.collectAsStateWithLifecycle()
    Column(
        Modifier.fillMaxWidth().heightIn(max = 260.dp).verticalScroll(rememberScrollState()).padding(horizontal = 12.dp),
        Arrangement.spacedBy(8.dp),
    ) {
        UpdateNotice(model, board, Modifier.padding(top = 8.dp))
        model.away?.let { WhileAway(model, it) }
        val held = board.holding ?: board.project(model.project)?.let(::finishing)
        if (held != null) Text(held, Modifier.padding(start = 4.dp, top = 6.dp), Ink.amber, style = MaterialTheme.typography.bodySmall)
        letters.forEach { Waiting(it, model.hub) }
    }
}

/** Workers are paused, but someone still finishes their part. */
private fun finishing(p: Project): String? {
    val busy = p.cards.filter { it.live && !p.running }.map { "#${it.id}" }
    return if (busy.isEmpty()) null else "Pausing, ${busy.joinToString(", ")} ${if (busy.size == 1) "is" else "are"} finishing"
}

@Composable
private fun WhileAway(model: Model, away: Away) = NoticeBox(if (away.needsYou) Ink.amber else Ink.green) {
    Faint("While you were away, ${ago(away.since)}")
    Text(away.words, style = MaterialTheme.typography.titleMedium)
    if (away.done.isNotEmpty()) Faint(away.done.joinToString(", "), lines = 2)
    Row(Modifier.align(Alignment.End), Arrangement.spacedBy(8.dp)) {
        Press("Got it") { model.away = null }
        if (away.needsYou) {
            Press("Show me", color = Ink.amber) {
                model.away = null
                model.openProject(null)
            }
        }
    }
}

@Composable
fun NoticeBox(edge: Color, modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    val shape = RoundedCornerShape(12.dp)
    Column(
        modifier.fillMaxWidth().padding(top = 8.dp).background(Ink.panel, shape).border(BorderStroke(1.dp, edge.copy(alpha = 0.45f)), shape)
            .padding(horizontal = 14.dp, vertical = 11.dp),
        Arrangement.spacedBy(4.dp),
        content = content,
    )
}
