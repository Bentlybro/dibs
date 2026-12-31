package local.dibs.ui.card

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.shapes.CardDetail
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.markdown.Markdown
import local.dibs.ui.pictures.PicturesFromPc

/** What the card asks for. */
@Composable
fun Task(model: Model, card: CardDetail) = Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
    PicturesFromPc(model, List(card.pictures) { "/card/${card.id}/picture/$it" })
    if (card.body.isEmpty() && card.doneWhen.isEmpty()) Faint("Only a title so far.")
    if (card.body.isNotEmpty()) Markdown(card.body)
    if (card.doneWhen.isNotEmpty()) {
        Heading(if (card.tryOut) "What to look at" else "Done when")
        Markdown(card.doneWhen)
    }
    if (card.uses.isNotEmpty()) {
        Heading("Needs open")
        Text(card.uses.joinToString(), style = MaterialTheme.typography.bodyMedium)
    }
    if (card.guides.isNotEmpty()) {
        Heading("Docs to read")
        card.guides.forEach { Text(it, style = MaterialTheme.typography.bodyMedium) }
    }
    if (card.said.isNotEmpty()) Fold("What you said", card.said, openAtFirst = card.rough)
    if (card.background.isNotEmpty()) Fold("Background", card.background)
    if (card.checkNotes.isNotEmpty()) Fold("What the checker tested", card.checkNotes)
}

@Composable
private fun Heading(words: String) = Text(words, Modifier.padding(top = 8.dp), Ink.faint, style = MaterialTheme.typography.titleSmall)
