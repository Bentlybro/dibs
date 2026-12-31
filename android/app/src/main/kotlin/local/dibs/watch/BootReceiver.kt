package local.dibs.watch

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import local.dibs.dibs

/** Keep watching after a restart or an update. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (context.dibs.pcs.all.value.isNotEmpty() && intent.action == Intent.ACTION_MY_PACKAGE_REPLACED) Alerts(context).updated(context.dibs.updates.version)
        if (context.dibs.vault.watching && context.dibs.pcs.all.value.isNotEmpty()) WatchService.set(context, true)
    }
}
