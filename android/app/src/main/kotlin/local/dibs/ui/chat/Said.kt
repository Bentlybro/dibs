package local.dibs.ui.chat

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Line
import local.dibs.data.shapes.Project
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.ago
import local.dibs.ui.look.markdown.Markdown
import local.dibs.ui.pictures.PicturesFromPc

/** The planner's words sit on the page. Yours, and trouble, get a bubble. */
@Composable
fun Said(model: Model, board: Board, p: Project, line: Line) {
    val pictures = List(line.pictures) { "/project/${p.id}/line/${line.id}/picture/$it" }
    val words = @Composable {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            if (line.text.isNotEmpty()) Markdown(line.text)
            if (board.canDoMore) PicturesFromPc(model, pictures) else if (pictures.isNotEmpty()) Faint("With pictures")
        }
    }
    when (line.who) {
        "board" -> Receipt(model, board, line)
        "you" -> Column(Modifier.fillMaxWidth(), Arrangement.spacedBy(3.dp), Alignment.End) {
            Column(Modifier.widthIn(max = 440.dp).background(Ink.lifted, RoundedCornerShape(12.dp)).padding(horizontal = 13.dp, vertical = 9.dp)) { words() }
            Faint(if (!line.sent) "Waiting for the planner" else if (line.ts > 0) ago(line.ts) else "")
        }
        "problem" -> {
            val shape = RoundedCornerShape(12.dp)
            Column(
                Modifier.background(Ink.red.copy(alpha = 0.1f), shape).border(BorderStroke(1.dp, Ink.red.copy(alpha = 0.35f)), shape).padding(horizontal = 13.dp, vertical = 9.dp),
            ) { words() }
        }
        else -> words()
    }
}
