package local.dibs.watch

import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
import android.os.IBinder
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.launch
import local.dibs.data.Link
import local.dibs.dibs

/** Keeps the connection open with the app closed, so alerts arrive right away. */
class WatchService : Service() {
    private val scope = MainScope()

    @OptIn(ExperimentalCoroutinesApi::class)
    override fun onCreate() {
        val app = dibs
        startForeground(ID, app.alerts.watching(app.pcs.all.value.any { it.link.value == Link.Online }), FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
        app.pcs.hold(this)
        scope.launch {
            app.pcs.all.flatMapLatest { all -> combine(all.map { it.link }) { links -> links.any { it == Link.Online } } }
                .distinctUntilChanged()
                .collect { app.alerts.update(ID, app.alerts.watching(it)) }
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int) = START_STICKY

    override fun onDestroy() {
        scope.cancel()
        dibs.pcs.release(this)
    }

    override fun onBind(intent: Intent?): IBinder? = null

    companion object {
        private const val ID = 1

        fun set(context: Context, on: Boolean) {
            val service = Intent(context, WatchService::class.java)
            if (on) context.startForegroundService(service) else context.stopService(service)
        }
    }
}
