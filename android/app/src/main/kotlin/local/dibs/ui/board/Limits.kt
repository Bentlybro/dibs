package local.dibs.ui.board

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Limit
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink

/** How much of your Claude plan is used, as small meters. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Limits(board: Board) {
    if (board.limits.isEmpty()) return
    FlowRow(horizontalArrangement = Arrangement.spacedBy(20.dp)) { board.limits.forEach { Meter(it, board.pauseAt) } }
}

@Composable
private fun Meter(l: Limit, pauseAt: Int) = Row(horizontalArrangement = Arrangement.spacedBy(9.dp), verticalAlignment = Alignment.CenterVertically) {
    Faint("Claude ${l.name}")
    Box(Modifier.width(84.dp).height(6.dp).background(Ink.line, CircleShape)) {
        val color = if (l.percent >= pauseAt * 0.85) Ink.amber else Ink.blue
        Box(Modifier.fillMaxWidth((l.percent / 100f).coerceIn(0f, 1f)).height(6.dp).background(color, CircleShape))
    }
    Faint("${l.percent}%")
}
