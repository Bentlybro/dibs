package local.dibs.ui.card

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import local.dibs.data.Acts
import local.dibs.data.shapes.CardDetail
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press
import local.dibs.ui.look.Pulse
import local.dibs.ui.look.since
import local.dibs.ui.look.stateColor

/** What is happening on a card in Doing, this moment. */
@Composable
fun Doing(model: Model, card: CardDetail) = Column(
    Modifier.fillMaxWidth().background(Ink.tile, RoundedCornerShape(12.dp)).padding(horizontal = 14.dp, vertical = 10.dp),
    Arrangement.spacedBy(4.dp),
) {
    val now by model.hub.now.collectAsStateWithLifecycle()
    Row(horizontalArrangement = Arrangement.spacedBy(9.dp), verticalAlignment = Alignment.CenterVertically) {
        if (card.live) Pulse(stateColor(card.state))
        Text(card.state, color = stateColor(card.state), style = MaterialTheme.typography.titleMedium)
        if (card.live && card.updated > 0) Faint(since(card.updated))
        Spacer(Modifier.weight(1f))
        // For when that session is gone. A worker does the card instead.
        if (card.held) Press("Put back in Todo") { model.press(Acts.giveBack(card.id)) } else Press("Stop") { model.press(Acts.stop(card.id)) }
    }
    if (card.live) Text(now.cards[card.id] ?: "Thinking", style = MaterialTheme.typography.bodyMedium, maxLines = 2, overflow = TextOverflow.Ellipsis)
    if (!card.running && card.live) Faint("Workers are paused. This one finishes its part, then waits.")
    if (!card.running && !card.live && !card.held) Faint("Carries on when you press Start.")
}
