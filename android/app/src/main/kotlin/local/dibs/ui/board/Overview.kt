package local.dibs.ui.board

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Card
import local.dibs.data.shapes.Project
import local.dibs.data.shapes.Status
import local.dibs.ui.Model
import local.dibs.ui.Page
import local.dibs.ui.Workers
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press

/** Waiting cards shown per project. */
private const val NEXT = 3

/** Every project at once: what needs you, and what is being worked on. */
@Composable
fun Overview(model: Model, board: Board, columns: Int, modifier: Modifier) {
    // Whoever needs you comes first, then whoever is busy.
    val sorted = board.projects.sortedWith(compareBy({ it.calls == 0 }, { it.count(Status.DOING) == 0 }))
    Column(modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(12.dp), Arrangement.spacedBy(12.dp)) {
        Limits(board)
        if (sorted.isEmpty()) {
            Faint("No projects yet.")
            if (board.canDoMore) Press("Add your projects", color = Ink.blue) { model.page = Page.AddProject }
        }
        // With two, the gap between them is where the screen folds.
        Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            for (n in 0 until columns) {
                Column(Modifier.weight(1f), Arrangement.spacedBy(12.dp)) {
                    sorted.filterIndexed { i, _ -> i % columns == n }.forEach { key(it.id) { Panel(model, it) } }
                }
            }
        }
    }
}

@Composable
private fun Panel(model: Model, p: Project) {
    val shape = RoundedCornerShape(14.dp)
    val edge = if (p.calls > 0) Ink.amber.copy(alpha = 0.7f) else Ink.panel
    val open = { c: Card ->
        model.openProject(p.id)
        model.openCard(c.id)
    }
    Column(
        Modifier.fillMaxWidth().background(Ink.panel, shape).border(BorderStroke(1.5.dp, edge), shape).padding(14.dp),
        Arrangement.spacedBy(8.dp),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(
                p.name,
                Modifier.weight(1f).clickable { model.openProject(p.id) }.padding(vertical = 8.dp),
                style = MaterialTheme.typography.titleLarge,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Press("Open") { model.openProject(p.id) }
            Workers(model, p)
        }
        if (p.calls > 0) Heading("Needs you", Ink.amber)
        p.questions.forEach { QuestionTile(model, p.id, it) }
        p.inColumn(Status.NEEDS_YOU).forEach { CardTile(model, it) { open(it) } }
        val doing = p.inColumn(Status.DOING)
        if (doing.isNotEmpty()) Heading("Doing", Ink.blue)
        doing.forEach { CardTile(model, it) { open(it) } }
        val todo = p.inColumn(Status.TODO)
        if (todo.isNotEmpty()) Heading("Up next", Ink.faint)
        todo.take(NEXT).forEach { CardTile(model, it) { open(it) } }
        val ideas = p.count(Status.IDEA)
        Faint("${todo.size} to do, $ideas ${if (ideas == 1) "idea" else "ideas"}, ${p.count(Status.DONE)} done")
    }
}

@Composable
private fun Heading(words: String, color: Color) = Text(words, Modifier.padding(top = 4.dp), color, style = MaterialTheme.typography.titleSmall)
