package local.dibs

import android.app.Application
import android.content.Context
import local.dibs.data.Pcs
import local.dibs.data.Vault
import local.dibs.update.Updates
import local.dibs.watch.Alerts
import local.dibs.watch.newsBetween

class DibsApp : Application() {
    lateinit var vault: Vault private set
    lateinit var pcs: Pcs private set
    lateinit var alerts: Alerts private set

    lateinit var updates: Updates private set

    /** You are looking at the board, so alerts would only be in the way. */
    @Volatile var onScreen = false

    override fun onCreate() {
        super.onCreate()
        vault = Vault(this)
        pcs = Pcs(this, vault)
        alerts = Alerts(this)
        updates = Updates(this)
        pcs.onNews = { hub, before, after ->
            // With one PC, its name is no news.
            val name = after.pc.takeIf { pcs.all.value.size > 1 }
            if (!onScreen && vault.watching) alerts.tell(newsBetween(before, after), hub.id, name)
        }
    }
}

val Context.dibs get() = applicationContext as DibsApp
