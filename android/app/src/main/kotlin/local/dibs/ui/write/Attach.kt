package local.dibs.ui.write

import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.speech.RecognizerIntent
import android.util.Log
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts.PickMultipleVisualMedia
import androidx.activity.result.contract.ActivityResultContracts.PickVisualMedia
import androidx.activity.result.contract.ActivityResultContracts.StartActivityForResult
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.core.content.FileProvider
import java.io.File
import local.dibs.ui.Draft
import local.dibs.ui.Model
import local.dibs.ui.look.Icons
import local.dibs.ui.look.IconPress

/** Say it, show a picture, or take one. */
@Composable
fun Attach(model: Model, draft: Draft) {
    val context = LocalContext.current
    var photo by rememberSaveable { mutableStateOf<Uri?>(null) }
    val speak = rememberLauncherForActivityResult(StartActivityForResult()) { result ->
        result.data?.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS)?.firstOrNull()?.let(draft::add)
    }
    val pick = rememberLauncherForActivityResult(PickMultipleVisualMedia()) { model.attach(draft, it) }
    val shoot = rememberLauncherForActivityResult(Shoot()) { ok -> photo?.takeIf { ok }?.let { model.attach(draft, listOf(it)) } }

    fun launch(what: () -> Unit) = try {
        what()
    } catch (e: ActivityNotFoundException) {
        model.toast = "This phone has no app for that."
    } catch (e: SecurityException) {
        Log.e("dibs", "Not allowed to open it", e)
        model.toast = "The phone didn't let dibs open that."
    }
    IconPress(Icons.Mic, "Speak") {
        val listen = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH)
            .putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
        launch { speak.launch(listen) }
    }
    IconPress(Icons.Picture, "Add pictures") { launch { pick.launch(PickVisualMediaRequest(PickVisualMedia.ImageOnly)) } }
    IconPress(Icons.Camera, "Take a photo") {
        val file = File(context.cacheDir, "camera").apply { mkdirs() }.resolve("photo.jpg")
        val uri = FileProvider.getUriForFile(context, "${context.packageName}.files", file)
        photo = uri
        launch { shoot.launch(uri) }
    }
}
