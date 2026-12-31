package local.dibs.ui.pair

import android.content.Context
import android.util.Log
import com.google.mlkit.vision.barcode.common.Barcode
import com.google.mlkit.vision.codescanner.GmsBarcodeScannerOptions
import com.google.mlkit.vision.codescanner.GmsBarcodeScanning

/** Google's own scanner screen, so dibs never needs the camera itself. */
fun scan(context: Context, found: (String) -> Unit, failed: (String) -> Unit) = try {
    val options = GmsBarcodeScannerOptions.Builder().setBarcodeFormats(Barcode.FORMAT_QR_CODE).enableAutoZoom().build()
    GmsBarcodeScanning.getClient(context, options).startScan()
        .addOnSuccessListener { code -> code.rawValue?.let(found) }
        .addOnFailureListener { failed(LATER) }
    Unit
} catch (e: RuntimeException) {
    Log.e("dibs", "The scanner broke", e)
    failed(LATER)
}

private const val LATER = "The scanner didn't open. It may still be downloading; try again in a minute."
