package local.dibs

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.core.content.IntentCompat
import local.dibs.ui.Model
import local.dibs.ui.Root
import local.dibs.ui.look.DibsTheme
import local.dibs.watch.Alerts
import local.dibs.watch.WatchService

class MainActivity : ComponentActivity() {
    private val model: Model by viewModels()

    /** You came for one thing, so show that. */
    private var aimed = false

    override fun onCreate(savedInstanceState: Bundle?) {
        val dark = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT)
        enableEdgeToEdge(dark, dark)
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) take(intent)
        setContent { DibsTheme { Root(model) } }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        take(intent)
    }

    override fun onStart() {
        super.onStart()
        dibs.onScreen = true
        // Opened some other way while something needs you: start where it shows.
        if (dibs.alerts.clear() && !aimed) model.showWaiting()
        aimed = false
        model.returned()
        dibs.pcs.hold(this)
        // Android may have stopped it meanwhile.
        if (model.watching && dibs.pcs.all.value.isNotEmpty()) WatchService.set(this, true)
    }

    override fun onStop() {
        super.onStop()
        model.left()
        dibs.onScreen = false
        dibs.pcs.release(this)
    }

    /** A tapped alert, or something shared from another app. */
    private fun take(intent: Intent) {
        if (intent.hasExtra(Alerts.PROJECT)) {
            aimed = true
            dibs.pcs.find(intent.getStringExtra(Alerts.PC))?.let(model::show)
            model.openProject(intent.getLongExtra(Alerts.PROJECT, -1))
            val card = intent.getLongExtra(Alerts.CARD, -1)
            if (card >= 0) model.openCard(card) else model.chat = intent.getBooleanExtra(Alerts.CHAT, true)
            model.page = null
        }
        if (intent.action != Intent.ACTION_SEND && intent.action != Intent.ACTION_SEND_MULTIPLE) return
        intent.getStringExtra(Intent.EXTRA_TEXT)?.let(model.box::add)
        val pictures = if (intent.action == Intent.ACTION_SEND) {
            listOfNotNull(IntentCompat.getParcelableExtra(intent, Intent.EXTRA_STREAM, Uri::class.java))
        } else {
            IntentCompat.getParcelableArrayListExtra(intent, Intent.EXTRA_STREAM, Uri::class.java).orEmpty()
        }
        model.attach(model.box, pictures)
    }
}
