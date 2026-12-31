package local.dibs.ui.pictures

import android.content.Context
import android.graphics.ImageDecoder
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import java.io.File
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import local.dibs.data.Hub
import local.dibs.data.Refused

/** Pictures from the PC. Each is fetched once and then kept, until Android needs the room. */
class Shots(context: Context, private val hub: Hub) {
    private val dir = File(context.cacheDir, "shots")

    /** Null when it can't be shown. `longest` is its longest side, to save memory. */
    suspend fun load(path: String, longest: Int): ImageBitmap? = try {
        // Another PC has other pictures under the same numbers.
        val file = File(dir, "${hub.vault.pc?.cert?.take(12)}${path.replace(Regex("\\W"), "-")}")
        withContext(Dispatchers.IO) { dir.mkdirs() }
        if (!file.exists()) hub.fetch(path, file)
        withContext(Dispatchers.IO) { decode(file, longest) }
    } catch (e: IOException) {
        null
    } catch (e: Refused) {
        null
    }

    private fun decode(file: File, longest: Int) = ImageDecoder.decodeBitmap(ImageDecoder.createSource(file)) { decoder, info, _ ->
        val scale = longest.toFloat() / maxOf(info.size.width, info.size.height)
        if (scale < 1) decoder.setTargetSize((info.size.width * scale).toInt().coerceAtLeast(1), (info.size.height * scale).toInt().coerceAtLeast(1))
    }.asImageBitmap()
}
