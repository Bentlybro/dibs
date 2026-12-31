package local.dibs.ui.board

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import local.dibs.data.shapes.Card
import local.dibs.data.shapes.Status
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Pulse
import local.dibs.ui.look.Tag
import local.dibs.ui.look.ago
import local.dibs.ui.look.columnColor
import local.dibs.ui.look.since
import local.dibs.ui.look.stateColor

/** One card. Tap to open; press and hold to pick several. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun CardTile(model: Model, c: Card, open: () -> Unit) {
    val now by model.hub.now.collectAsStateWithLifecycle()
    val touch = LocalHapticFeedback.current
    val color = if (c.state.isEmpty()) columnColor(c.status) else stateColor(c.state)
    val (picked, picking) = (c.id in model.picked) to model.picked.isNotEmpty()
    val edge = when {
        picked || model.card == c.id -> Ink.blue
        c.live || c.status == Status.NEEDS_YOU -> color.copy(alpha = 0.45f)
        else -> Ink.line.copy(alpha = 0.7f)
    }
    val shape = RoundedCornerShape(10.dp)
    Column(
        Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(if (picked) Ink.picked else Ink.tile)
            .border(BorderStroke(1.dp, edge), shape)
            .semantics { selected = picked }
            .combinedClickable(
                onLongClickLabel = "Pick",
                onLongClick = {
                    if (c.canPick) {
                        touch.performHapticFeedback(HapticFeedbackType.LongPress)
                        model.pick(c.id)
                    }
                },
            ) { if (!picking) open() else if (c.canPick) model.pick(c.id) }
            .padding(horizontal = 13.dp, vertical = 11.dp),
        Arrangement.spacedBy(5.dp),
    ) {
        Text(title(c), style = MaterialTheme.typography.titleSmall)
        if (c.note.isNotEmpty()) Faint(c.note, lines = 3)
        now.cards[c.id]?.let { Text(it, color = color, style = MaterialTheme.typography.bodySmall, maxLines = 1) }
        if (c.status != Status.IDEA || c.first) Footer(c)
    }
}

/** Ideas are many, so their number goes behind the title to save a line. */
private fun title(c: Card) = buildAnnotatedString {
    append(c.title)
    if (c.status == Status.IDEA) {
        withStyle(SpanStyle(Ink.faint, 13.sp, FontWeight.Normal)) { append("  #${c.id}") }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Footer(c: Card) = FlowRow(
    horizontalArrangement = Arrangement.spacedBy(7.dp),
    verticalArrangement = Arrangement.spacedBy(3.dp),
    itemVerticalAlignment = Alignment.CenterVertically,
) {
    if (c.status != Status.IDEA) Faint("#${c.id}")
    if (c.live) Pulse(stateColor(c.state))
    if (c.state.isNotEmpty()) Tag(c.state, stateColor(c.state))
    if (c.live) Faint(since(c.updated))
    if (c.status == Status.DONE) Faint(ago(c.updated))
    if (c.first && (c.status == Status.TODO || c.status == Status.IDEA)) Tag("First", Ink.amber)
    if (c.status == Status.TODO && c.after.isNotEmpty()) {
        val after = "after " + c.after.joinToString { "#$it" }
        // Workers never take ideas, so this one would wait forever.
        if (c.stuck) Text("$after, still an idea", color = Ink.amber, style = MaterialTheme.typography.bodySmall) else Faint(after)
    }
    if (c.status == Status.DONE || c.status == Status.NEEDS_YOU) LineCounts(c.added, c.removed)
}

@Composable
fun LineCounts(added: Int, removed: Int) {
    if (added + removed == 0) return
    Text("+$added", color = Ink.green, style = MaterialTheme.typography.bodySmall)
    Text("-$removed", color = Ink.red, style = MaterialTheme.typography.bodySmall)
}
