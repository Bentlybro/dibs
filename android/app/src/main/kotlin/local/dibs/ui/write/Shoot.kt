package local.dibs.ui.write

import android.content.ClipData
import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.activity.result.contract.ActivityResultContracts.TakePicture

/** Opens the camera app, and says outright that it may write the photo here. */
class Shoot : TakePicture() {
    override fun createIntent(context: Context, input: Uri) = super.createIntent(context, input).apply {
        clipData = ClipData.newRawUri("", input)
        addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
}
