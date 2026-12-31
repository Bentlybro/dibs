package local.dibs.ui.write

import android.graphics.BitmapFactory
import androidx.compose.foundation.Image
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.background
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import local.dibs.ui.Draft
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink

/** The pictures that go with what you're writing. Tap one to take it off. */
@Composable
fun Pictures(draft: Draft) {
    if (draft.pictures.isEmpty()) return
    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        items(draft.pictures, { it }) { path ->
            Box(Modifier.size(64.dp).clip(RoundedCornerShape(10.dp)).background(Ink.line).clickable(onClickLabel = "Take off") { draft.remove(path) }) {
                val image by produceState<ImageBitmap?>(null, path) { value = withContext(Dispatchers.IO) { small(path) } }
                image?.let { Image(it, "Picture", Modifier.size(64.dp), contentScale = ContentScale.Crop) }
                Box(Modifier.align(Alignment.TopEnd).size(22.dp).background(Ink.bg.copy(alpha = 0.8f), CircleShape), Alignment.Center) {
                    Icon(Icons.Close, null, Modifier.size(13.dp), Ink.text)
                }
            }
        }
    }
}

private fun small(path: String): ImageBitmap? =
    BitmapFactory.decodeFile(path, BitmapFactory.Options().apply { inSampleSize = 8 })?.asImageBitmap()
