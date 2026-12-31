package local.dibs.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.Link
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Project
import local.dibs.ui.board.CardList
import local.dibs.ui.board.Columns
import local.dibs.ui.board.Overview
import local.dibs.ui.board.PickedBar
import local.dibs.ui.card.CardPane
import local.dibs.ui.chat.ChatPane
import local.dibs.ui.write.WriteBox

/** Open, the screen is wide enough for two halves with the fold between them. */
private val TWO_HALVES = 640.dp

@Composable
fun Main(model: Model, board: Board, link: Link) = BoxWithConstraints(Modifier.fillMaxSize()) {
    val project = board.project(model.project)
    BackHandler(model.picked.isNotEmpty() || model.card != null || model.project != null) {
        when {
            model.picked.isNotEmpty() -> model.picked = emptySet()
            model.wide -> model.wide = false
            model.card != null -> model.openCard(null)
            model.chat -> model.chat = false
            else -> model.openProject(null)
        }
    }
    if (maxWidth >= TWO_HALVES) Inside(model, board, link, project) else Cover(model, board, link, project)
}

/** The small screen: one thing at a time. */
@Composable
private fun Cover(model: Model, board: Board, link: Link, project: Project?) {
    val card = model.card
    if (card != null) return CardPane(model, board, card, inHalf = false)
    Column(Modifier.fillMaxSize()) {
        TopBar(model, board, link)
        if (project != null) ProjectBar(model, board, project, roomy = false)
        Notices(model, board)
        val rest = Modifier.weight(1f)
        when {
            project == null -> Overview(model, board, 1, rest)
            model.chat -> ChatPane(model, board, project, rest)
            else -> CardList(model, project, rest)
        }
        Bottom(model, board, project, roomy = false)
    }
}

/** The whole board at a glance. What you open takes the right half, up to the fold. */
@Composable
private fun Inside(model: Model, board: Board, link: Link, project: Project?) {
    val card = model.card
    if (card != null && model.wide) return CardPane(model, board, card, inHalf = true)
    val beside = card != null || (project != null && model.chat)
    Row(Modifier.fillMaxSize()) {
        Column(Modifier.weight(1f).padding(end = if (beside) 8.dp else 0.dp)) {
            TopBar(model, board, link)
            if (project != null) ProjectBar(model, board, project, roomy = !beside)
            Notices(model, board)
            val rest = Modifier.weight(1f)
            when {
                project == null -> Overview(model, board, if (beside) 1 else 2, rest)
                beside -> CardList(model, project, rest)
                else -> Columns(model, project, rest)
            }
            Bottom(model, board, project, roomy = !beside)
        }
        if (beside) {
            Box(Modifier.weight(1f).padding(start = 8.dp)) {
                if (card != null) CardPane(model, board, card, inHalf = true) else if (project != null) ChatPane(model, board, project, Modifier)
            }
        }
    }
}

@Composable
private fun Bottom(model: Model, board: Board, project: Project?, roomy: Boolean) =
    if (project != null && model.picked.isNotEmpty()) PickedBar(model, project) else WriteBox(model, board, roomy)
