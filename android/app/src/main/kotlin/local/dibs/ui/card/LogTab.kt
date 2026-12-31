package local.dibs.ui.card

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import local.dibs.data.shapes.Log
import local.dibs.data.shapes.LogLine
import local.dibs.data.shapes.LogStep
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Loaded
import local.dibs.ui.look.Press
import local.dibs.ui.look.ago
import local.dibs.ui.look.loaded
import local.dibs.ui.look.markdown.Markdown

/** Everything the agents did, newest first. Tap a step for what went in and came out. */
fun LazyListScope.log(model: Model, card: Long, loaded: Loaded<Log>?, showAll: () -> Unit) {
    val log = loaded?.it ?: return item { Faint(loaded?.problem ?: "Loading") }
    if (log.lines.isEmpty()) item { Faint("Nobody has worked on this yet.") }
    items(log.lines.asReversed(), { "log ${it.id}" }) { l ->
        when (l.kind) {
            "step" -> Step(model, card, l)
            "say" -> Markdown(l.text, Modifier.padding(vertical = 6.dp))
            else -> Fold(l.title.ifEmpty { l.text.lineSequence().first() }, l.text, Ink.faint, ago(l.ts), dot(l.kind))
        }
    }
    if (log.earlier > 0) item { Press("Show ${log.earlier} earlier lines", Modifier.padding(top = 8.dp), onClick = showAll) }
}

@Composable
private fun Step(model: Model, card: Long, l: LogLine) {
    var open by rememberSaveable { mutableStateOf(false) }
    val words = buildAnnotatedString {
        withStyle(SpanStyle(if (l.failed) Ink.red else Ink.text.copy(alpha = 0.85f))) { append(if (l.failed) "${l.title}  failed" else l.title) }
        withStyle(SpanStyle(Ink.faint)) { append("  ${l.text}") }
    }
    Column {
        Text(
            words,
            Modifier.fillMaxWidth().clickable { open = !open }.padding(vertical = 7.dp),
            style = MaterialTheme.typography.bodySmall,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        if (open) InAndOut(model, "/card/$card/log/${l.id}")
    }
}

@Composable
private fun InAndOut(model: Model, path: String) {
    val loaded by loaded<LogStep>(model.hub, path)
    val step = loaded.it ?: return Faint(loaded.problem ?: "Loading")
    Column(Modifier.padding(bottom = 8.dp), Arrangement.spacedBy(6.dp)) {
        if (step.wentIn.isNotBlank()) Raw(step.wentIn)
        val out = step.cameOut
        if (out == null) Faint("No result yet.") else if (out.isNotBlank()) Raw(out) else Faint("It gave nothing back.")
    }
}

@Composable
private fun Raw(text: String) = SelectionContainer(
    Modifier.fillMaxWidth().background(Ink.field, RoundedCornerShape(8.dp)).heightIn(max = 280.dp).verticalScroll(rememberScrollState()).padding(10.dp),
) { Text(text, style = MaterialTheme.typography.bodySmall, fontFamily = FontFamily.Monospace) }
