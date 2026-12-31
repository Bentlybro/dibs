package local.dibs.ui.card

import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import local.dibs.data.shapes.CardDetail
import local.dibs.data.shapes.Status
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.ago

/** Anything longer is a result, not a remark. */
private const val LONG = 160

/** The parts worth reading, newest first. */
fun LazyListScope.story(card: CardDetail) {
    if (card.story.isEmpty()) item { Faint("Nothing has happened yet.") }
    // The latest result is what you came for, unless it's in the box above already.
    val result = card.story.lastOrNull { it.title.isNotEmpty() && it.body.length > LONG }?.takeIf { card.status != Status.NEEDS_YOU }
    items(card.story.asReversed(), { "story ${it.id}" }) { e ->
        val ink = when (e.kind) {
            "board" -> Ink.faint
            "error" -> Ink.red
            else -> Ink.text
        }
        val title = e.title.ifEmpty { e.body.lineSequence().first() }
        Fold(title, e.body, ink, ago(e.ts), dot(e.kind), openAtFirst = e == result)
    }
}

fun dot(kind: String) = when (kind) {
    "say" -> Ink.text
    "note" -> Ink.blue
    "you" -> Ink.amber
    "error" -> Ink.red
    else -> Ink.faint
}
