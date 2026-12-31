package local.dibs.update

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.content.pm.PackageInstaller.SessionParams
import java.io.File
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.withContext
import local.dibs.data.Hub
import local.dibs.data.Refused

sealed interface Update {
    data object None : Update

    /** From 0 to 1. */
    data class Getting(val part: Float) : Update

    /** Android has it. It may ask you first. */
    data object Installing : Update

    data class Failed(val why: String) : Update
}

/** Gets a newer version of the app from a PC and hands it to Android. */
class Updates(private val context: Context) {
    private val packages = context.packageManager
    private val file = File(context.cacheDir, "update.apk")

    val state: StateFlow<Update> field = MutableStateFlow<Update>(Update.None)

    val version = packages.getPackageInfo(context.packageName, 0).longVersionCode

    /** Android only installs from apps you allowed to. */
    val allowed get() = packages.canRequestPackageInstalls()

    suspend fun run(hub: Hub) {
        if (state.value is Update.Getting || state.value is Update.Installing) return
        state.value = Update.Getting(0f)
        state.value = try {
            hub.fetch("/phone-app", file) { state.value = Update.Getting(it) }
            check()
            state.value = Update.Installing
            withContext(Dispatchers.IO) { install() }
            Update.Installing
        } catch (e: IOException) {
            Update.Failed(e.message ?: "It didn't arrive.")
        } catch (e: Refused) {
            Update.Failed(e.message.orEmpty())
        }
    }

    /** What Android says about it. */
    fun answered(status: Int, why: String?) {
        state.value = when (status) {
            PackageInstaller.STATUS_SUCCESS, PackageInstaller.STATUS_FAILURE_ABORTED -> Update.None
            PackageInstaller.STATUS_FAILURE_BLOCKED -> Update.Failed("Your phone blocked it. On a Samsung that is Auto Blocker, under Security and privacy.")
            PackageInstaller.STATUS_FAILURE_CONFLICT -> Update.Failed("It was signed with another key, so Android can't put it over this one.")
            PackageInstaller.STATUS_FAILURE_STORAGE -> Update.Failed("There isn't enough room on the phone.")
            else -> Update.Failed("Android didn't install it. ${why.orEmpty()}".trim())
        }
    }

    /** Android checks who signed it. This is for a clear answer when it's the wrong file. */
    private fun check() {
        val found = packages.getPackageArchiveInfo(file.path, 0) ?: throw IOException("The update didn't arrive in one piece.")
        if (found.packageName != context.packageName) throw IOException("Your PC sent another app.")
        if (found.longVersionCode <= version) throw IOException("You already have this version.")
    }

    private fun install() {
        val params = SessionParams(SessionParams.MODE_FULL_INSTALL).apply {
            setAppPackageName(context.packageName)
            setSize(file.length())
            // An app may update itself without asking again.
            setRequireUserAction(SessionParams.USER_ACTION_NOT_REQUIRED)
        }
        val installer = packages.packageInstaller
        val id = installer.createSession(params)
        installer.openSession(id).use { session ->
            session.openWrite("dibs", 0, file.length()).use { out ->
                file.inputStream().use { it.copyTo(out) }
                session.fsync(out)
            }
            val tell = Intent(context, Answer::class.java)
            // Android fills in the answer, so this one has to be changeable.
            session.commit(PendingIntent.getBroadcast(context, id, tell, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE).intentSender)
        }
        file.delete()
    }
}
