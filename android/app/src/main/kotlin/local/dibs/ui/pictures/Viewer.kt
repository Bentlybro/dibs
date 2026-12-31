package local.dibs.ui.pictures

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.IconPress
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink

private data class Shown(val image: ImageBitmap? = null, val done: Boolean = false)

/** One picture, as big as the screen. Pinch to look closer. */
@Composable
fun Viewer(model: Model, path: String) {
    BackHandler { model.viewing = null }
    val shown by produceState(Shown(), path) { value = Shown(model.shots.load(path, LARGE), true) }
    var zoom by remember(path) { mutableFloatStateOf(1f) }
    var at by remember(path) { mutableStateOf(Offset.Zero) }
    val move = Modifier.pointerInput(path) {
        detectTransformGestures { _, pan, by, _ ->
            zoom = (zoom * by).coerceIn(1f, 8f)
            val (w, h) = size.width * (zoom - 1) / 2 to size.height * (zoom - 1) / 2
            at = Offset((at.x + pan.x).coerceIn(-w, w), (at.y + pan.y).coerceIn(-h, h))
        }
    }
    Box(Modifier.fillMaxSize().background(Ink.bg).then(move), Alignment.Center) {
        val image = shown.image
        if (image != null) {
            Image(image, "Picture", Modifier.fillMaxSize().graphicsLayer(zoom, zoom, translationX = at.x, translationY = at.y))
        } else {
            Faint(if (shown.done) "That picture can't be shown." else "Getting the picture...")
        }
        IconPress(Icons.Close, "Close", Modifier.align(Alignment.TopEnd).padding(8.dp).background(Ink.bg.copy(alpha = 0.7f), CircleShape)) { model.viewing = null }
    }
}

private const val LARGE = 3000
