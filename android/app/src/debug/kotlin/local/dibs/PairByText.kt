package local.dibs

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.Dispatchers
import local.dibs.data.Invite

/** Test builds only: an emulator has no camera to scan the code with. */
class PairByText : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val invite = Invite.parse(intent.getStringExtra("link").orEmpty())
        if (invite != null) dibs.vault.lastPc = runBlocking(Dispatchers.IO) { dibs.pcs.pair(invite, "Emulator") }.id
        startActivity(Intent(this, MainActivity::class.java))
        finish()
    }
}
