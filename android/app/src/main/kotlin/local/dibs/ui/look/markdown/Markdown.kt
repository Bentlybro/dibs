package local.dibs.ui.look.markdown

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import local.dibs.ui.look.Ink

/** Draws the Markdown agents write. Press and hold to copy from it. */
@Composable
fun Markdown(text: String, modifier: Modifier = Modifier, color: Color = Ink.text) {
    val parts = remember(text) { blocks(text) }
    SelectionContainer(modifier) {
        Column(verticalArrangement = Arrangement.spacedBy(5.dp)) { for (b in parts) Part(b, color) }
    }
}

@Composable
private fun Part(b: Block, color: Color) {
    val body = MaterialTheme.typography.bodyMedium
    when (b) {
        is Block.Heading -> Text(inline(b.text), Modifier.padding(top = 4.dp), color, style = MaterialTheme.typography.titleMedium)
        is Block.Words -> Text(inline(b.text), color = color, style = body)
        // Its own column, so a second line starts under the first.
        is Block.Item -> Row(Modifier.padding(start = (4 + 16 * b.depth.coerceAtMost(5)).dp), Arrangement.spacedBy(8.dp)) {
            Text(b.mark, color = Ink.faint, style = body)
            Text(inline(b.text), color = color, style = body)
        }
        is Block.Code -> Text(
            b.text,
            Modifier.fillMaxWidth().background(Ink.field, RoundedCornerShape(8.dp)).padding(horizontal = 11.dp, vertical = 8.dp),
            style = MaterialTheme.typography.bodySmall,
            fontFamily = FontFamily.Monospace,
        )
        is Block.Table -> Table(b.rows, color)
        is Block.Quote -> Row(Modifier.height(IntrinsicSize.Min)) {
            Spacer(Modifier.width(3.dp).fillMaxHeight().background(Ink.line))
            Text(inline(b.text), Modifier.padding(start = 10.dp), Ink.faint, style = body)
        }
        Block.Rule -> HorizontalDivider(Modifier.padding(vertical = 4.dp), color = Ink.line)
        Block.Gap -> Spacer(Modifier.height(3.dp))
    }
}

/** Always fits: a column gets room for how much is in it. */
@Composable
private fun Table(rows: List<List<String>>, color: Color) = Column {
    val shares = List(rows.maxOf { it.size }) { c -> rows.maxOf { it.getOrElse(c) { "" }.length }.coerceIn(5, 40).toFloat() }
    rows.forEachIndexed { r, row ->
        val back = if (r == 0) Modifier.background(Ink.line.copy(alpha = 0.6f), RoundedCornerShape(5.dp)) else Modifier
        Row(back.fillMaxWidth().padding(horizontal = 8.dp, vertical = 5.dp), Arrangement.spacedBy(12.dp)) {
            shares.forEachIndexed { c, share ->
                val weight = if (r == 0) FontWeight.SemiBold else null
                Text(inline(row.getOrElse(c) { "" }), Modifier.weight(share), color, style = MaterialTheme.typography.bodySmall, fontWeight = weight)
            }
        }
        if (r in 1 until rows.lastIndex) HorizontalDivider(color = Ink.line)
    }
}
