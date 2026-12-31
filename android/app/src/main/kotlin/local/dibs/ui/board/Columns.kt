package local.dibs.ui.board

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.coerceIn
import androidx.compose.ui.unit.dp
import local.dibs.data.shapes.Project
import local.dibs.data.shapes.Status
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink

private val GAP = 12.dp
private val STRIP = 42.dp

/** How far an open column may shrink and grow. */
private val NARROW = 196.dp
private val WIDE = 420.dp

/** The board as on the PC: five columns side by side. Empty ones fold to a strip. */
@Composable
fun Columns(model: Model, p: Project, modifier: Modifier) = BoxWithConstraints(modifier.fillMaxWidth().padding(horizontal = 12.dp).padding(top = 10.dp)) {
    val folded = Status.columns.filter { it in model.folded || howMany(p, it) == 0 }
    val open = (Status.columns.size - folded.size).coerceAtLeast(1)
    val width = ((maxWidth - GAP * (Status.columns.size - 1) - STRIP * folded.size) / open).coerceIn(NARROW, WIDE)
    Row(Modifier.fillMaxHeight().horizontalScroll(rememberScrollState()), Arrangement.spacedBy(GAP)) {
        for (s in Status.columns) if (s in folded) Strip(model, p, s) else Open(model, p, s, width)
    }
}

@Composable
private fun Open(model: Model, p: Project, status: String, width: Dp) = Column(Modifier.width(width).fillMaxHeight()) {
    val calling = status == Status.NEEDS_YOU
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(8.dp)).clickable(onClickLabel = "Fold away") { model.fold(status) }.heightIn(min = 38.dp).padding(horizontal = 4.dp),
        Arrangement.spacedBy(8.dp),
        Alignment.CenterVertically,
    ) {
        Text(Status.name(status), color = if (calling) Ink.amber else Ink.text, style = MaterialTheme.typography.titleMedium)
        Faint("${howMany(p, status)}")
    }
    LazyColumn(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) { tiles(model, p, status) }
}

/** A folded column: its name and how many cards it holds. */
@Composable
private fun Strip(model: Model, p: Project, status: String) {
    val count = howMany(p, status)
    val ink = if (status == Status.NEEDS_YOU && count > 0) Ink.amber else Ink.faint
    Column(
        Modifier
            .width(STRIP)
            .fillMaxHeight()
            .clip(RoundedCornerShape(10.dp))
            .background(Ink.panel)
            .clickable(count > 0, onClickLabel = "Open this column") { model.fold(status) }
            .semantics { contentDescription = "${Status.name(status)}, $count, folded" }
            .padding(vertical = 14.dp),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterHorizontally,
    ) {
        if (count > 0) Text("$count", color = ink, style = MaterialTheme.typography.labelMedium)
        Text(Status.name(status), Modifier.sideways(), ink, style = MaterialTheme.typography.labelLarge, maxLines = 1, softWrap = false)
    }
}

/** Turned a quarter, and taking the room it then needs. */
private fun Modifier.sideways() = layout { measurable, limits ->
    val it = measurable.measure(limits.copy(minWidth = 0, maxWidth = limits.maxHeight, minHeight = 0))
    layout(it.height, it.width) { it.place((it.height - it.width) / 2, (it.width - it.height) / 2) }
}.rotate(90f)
