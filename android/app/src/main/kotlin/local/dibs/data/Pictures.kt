package local.dibs.data

import android.content.Context
import android.graphics.Bitmap
import android.graphics.ImageDecoder
import android.net.Uri
import java.io.File
import java.util.UUID
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private const val LONGEST_SIDE = 2000

/** Copy a photo into the app, small enough to send quickly. */
suspend fun keepPicture(context: Context, from: Uri): String = withContext(Dispatchers.IO) {
    val source = ImageDecoder.createSource(context.contentResolver, from)
    val image = ImageDecoder.decodeBitmap(source) { decoder, info, _ ->
        decoder.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
        val (w, h) = info.size.width to info.size.height
        val scale = LONGEST_SIDE.toFloat() / maxOf(w, h)
        if (scale < 1) decoder.setTargetSize((w * scale).toInt().coerceAtLeast(1), (h * scale).toInt().coerceAtLeast(1))
    }
    val dir = File(context.filesDir, "pictures").apply { mkdirs() }
    val file = File(dir, "${UUID.randomUUID()}.jpg")
    file.outputStream().use { image.compress(Bitmap.CompressFormat.JPEG, 88, it) }
    file.path
}
