package local.dibs.ui.card

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import local.dibs.data.shapes.Changes
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Loaded

/** The card's diff, file by file. Long lines wrap. */
fun LazyListScope.changes(loaded: Loaded<Changes>?) {
    val changes = loaded?.it ?: return item { Faint(loaded?.problem ?: "Loading") }
    if (changes.lines.isEmpty()) return item { Faint("No files changed.") }
    // Which file it is says enough; git's own lines about it are noise here.
    items(changes.lines.filterNot { l -> noise.any(l::startsWith) }) { DiffLine(it) }
    if (changes.cut > 0) item { Faint("${changes.cut} more lines are on your PC.", Modifier.padding(top = 8.dp)) }
}

private val noise = listOf("index ", "--- ", "+++ ", "new file mode", "deleted file mode", "old mode", "new mode", "similarity index", "rename ")

@Composable
private fun DiffLine(line: String) {
    if (line.startsWith("diff ")) {
        val file = line.substringAfterLast(" b/")
        return Text(file, Modifier.fillMaxWidth().padding(top = 14.dp, bottom = 6.dp), style = MaterialTheme.typography.titleSmall)
    }
    val color = when (line.firstOrNull()) {
        '+' -> Ink.green
        '-' -> Ink.red
        '@' -> Ink.blue
        else -> Ink.faint
    }
    val back = if (color == Ink.green || color == Ink.red) color.copy(alpha = 0.08f) else Color.Transparent
    Text(
        line,
        Modifier.fillMaxWidth().background(back).padding(horizontal = 8.dp, vertical = 1.dp),
        color,
        style = MaterialTheme.typography.bodySmall,
        fontFamily = FontFamily.Monospace,
    )
}
