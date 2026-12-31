package local.dibs.ui.pictures

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.dp
import local.dibs.ui.Model
import local.dibs.ui.look.Ink

/** Small versions of pictures on the PC. Tap one to see it. */
@Composable
fun PicturesFromPc(model: Model, paths: List<String>) {
    if (paths.isEmpty()) return
    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        items(paths) { path ->
            val image by produceState<ImageBitmap?>(null, path) { value = model.shots.load(path, SMALL) }
            Box(Modifier.size(76.dp).clip(RoundedCornerShape(10.dp)).background(Ink.line).clickable(onClickLabel = "Look at it") { model.viewing = path }) {
                image?.let { Image(it, "Picture", Modifier.size(76.dp), contentScale = ContentScale.Crop) }
            }
        }
    }
}

private const val SMALL = 300
