package local.dibs.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.repeatOnLifecycle
import local.dibs.data.Link
import local.dibs.data.shapes.Board
import local.dibs.ui.dreamport.Dreamports
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.pages.AddProject
import local.dibs.ui.pages.EarlierChats
import local.dibs.ui.pages.ProjectPage
import local.dibs.ui.pair.PairScreen
import local.dibs.ui.pictures.Viewer
import local.dibs.ui.settings.SettingsScreen

@Composable
fun Root(model: Model) {
    val paired by model.pcs.all.collectAsStateWithLifecycle()
    LaunchedEffect(paired) { model.settle(paired) }
    // Nothing on screen may stay from the PC before.
    key(model.hub) { OnePc(model) }
}

@Composable
private fun OnePc(model: Model) {
    val link by model.hub.link.collectAsStateWithLifecycle()
    val look by model.hub.look.collectAsStateWithLifecycle()
    val board = look?.board
    val snack = remember { SnackbarHostState() }
    LaunchedEffect(model.toast) {
        model.toast?.let { snack.showSnackbar(it) }
        model.toast = null
    }
    LaunchedEffect(link, look?.rev) { if (link == Link.Online && board != null) model.arrived(board) }
    val owner = LocalLifecycleOwner.current
    LaunchedEffect(owner, link, board?.canDoMore == true && board.busy) {
        if (link != Link.Online || board == null || !board.canDoMore || !board.busy) return@LaunchedEffect
        owner.repeatOnLifecycle(Lifecycle.State.STARTED) { model.hub.followNow() }
    }
    Box(Modifier.fillMaxSize().background(Ink.bg).safeDrawingPadding()) {
        val page = model.page
        when {
            link == Link.Unpaired -> PairScreen(model)
            page == Page.Settings -> SettingsScreen(model, board)
            board == null -> {
                PcSwitch(model, Modifier.padding(12.dp))
                Faint("Looking for your PC...", Modifier.align(Alignment.Center))
            }
            page != null -> Shown(model, board, page)
            else -> Main(model, board, link)
        }
        model.viewing?.let { Viewer(model, it) }
        SnackbarHost(snack, Modifier.align(Alignment.TopCenter).widthIn(max = 480.dp))
    }
}

@Composable
private fun Shown(model: Model, board: Board, page: Page) = when (page) {
    is Page.Project -> board.project(page.id)?.let { ProjectPage(model, it) }
    is Page.EarlierChats -> board.project(page.project)?.let { EarlierChats(model, it) }
    Page.AddProject -> AddProject(model)
    Page.Dreamports -> Dreamports(model)
    Page.Settings -> SettingsScreen(model, board)
}
