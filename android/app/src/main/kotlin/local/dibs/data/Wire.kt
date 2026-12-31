package local.dibs.data

import java.io.File
import java.io.IOException
import kotlin.coroutines.resumeWithException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import local.dibs.data.shapes.Look
import local.dibs.data.shapes.json
import okhttp3.Call
import okhttp3.Callback
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody
import okhttp3.RequestBody.Companion.asRequestBody
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.Response

/** The PC answered, and said no. */
class Refused(val code: Int, message: String) : Exception(message)

private val JSON = "application/json".toMediaType()
private val JPEG = "image/jpeg".toMediaType()

/** Talks to one PC, over whichever of its addresses works. */
class Wire(pc: Pc) {
    private val http: OkHttpClient = clientFor(pc.cert)

    /** May learn new addresses for the same PC. */
    @Volatile var pc: Pc = pc

    @Volatile private var at: String? = null

    suspend fun look(have: String, wait: Int): Look = json.decodeFromString(ask("/board?wait=$wait&have=$have"))

    /** The answer to any question, as text. */
    suspend fun ask(path: String): String = ask(path, null)

    /** A picture or another file. `progress` hears how much of it is here, from 0 to 1. */
    suspend fun fetch(path: String, into: File, progress: (Float) -> Unit = {}) = via { host ->
        http.fetch(pc, host, path, into, progress)
    }

    suspend fun act(body: JsonObject) {
        ask("/act", body.toString().toRequestBody(JSON))
    }

    suspend fun picture(file: File): String = field(ask("/picture", file.asRequestBody(JPEG)), "name")

    private suspend fun ask(path: String, body: RequestBody?): String = via { host -> http.send(pc, host, path, body) }

    private suspend fun <T> via(talk: suspend (String) -> T): T {
        val host = at ?: find().also { at = it }
        try {
            return talk(host)
        } catch (e: IOException) {
            // Look for it again next time: you may have left home.
            at = null
            throw e
        }
    }

    /** The first address that answers. */
    private suspend fun find(): String = coroutineScope {
        val pc = pc
        val answers = Channel<String?>(pc.addresses.size)
        val tries = pc.addresses.map { host ->
            launch {
                val ok = try {
                    http.send(pc, host, "/board?wait=0", null)
                    true
                } catch (e: Refused) {
                    // It is there. The real request will say what is wrong.
                    true
                } catch (e: IOException) {
                    false
                }
                answers.send(host.takeIf { ok })
            }
        }
        var found: String? = null
        for (i in pc.addresses.indices) {
            found = answers.receive()
            if (found != null) break
        }
        tries.forEach { it.cancel() }
        found ?: throw IOException("Can't reach your PC.")
    }

    companion object {
        /** Trade the code on screen for this phone's own key. */
        suspend fun pair(invite: Invite, name: String): Pc = coroutineScope {
            val blank = Pc(invite.addresses, invite.port, invite.cert, "none")
            val host = Wire(blank).find()
            val body = json.encodeToString(Hello(invite.code, name)).toRequestBody(JSON)
            blank.copy(key = field(clientFor(invite.cert).send(blank, host, "/pair", body), "key"))
        }
    }
}

@Serializable
private data class Hello(val code: String, val name: String)

private fun field(text: String, name: String) = json.parseToJsonElement(text).jsonObject.getValue(name).jsonPrimitive.content

private suspend fun OkHttpClient.open(pc: Pc, host: String, path: String, body: RequestBody?): Response {
    val request = Request.Builder().url("https://$host:${pc.port}$path").header("Authorization", "Bearer ${pc.key}")
    if (body != null) request.post(body)
    val response = newCall(request.build()).await()
    if (response.isSuccessful) return response
    val text = withContext(Dispatchers.IO) { response.use { it.body.string() } }
    throw Refused(response.code, runCatching { field(text, "error") }.getOrDefault("Error ${response.code}"))
}

private suspend fun OkHttpClient.send(pc: Pc, host: String, path: String, body: RequestBody?): String {
    val response = open(pc, host, path, body)
    return withContext(Dispatchers.IO) { response.use { it.body.string() } }
}

/** Nothing else ever sees a file that is only half here. */
private suspend fun OkHttpClient.fetch(pc: Pc, host: String, path: String, into: File, progress: (Float) -> Unit) {
    val response = open(pc, host, path, null)
    withContext(Dispatchers.IO) {
        val part = File(into.path + ".part")
        response.use { r ->
            val size = r.body.contentLength()
            part.outputStream().use { out ->
                val from = r.body.byteStream()
                val some = ByteArray(64 * 1024)
                var got = 0L
                while (true) {
                    ensureActive()
                    val n = from.read(some)
                    if (n < 0) break
                    out.write(some, 0, n)
                    got += n
                    if (size > 0) progress(got.toFloat() / size)
                }
            }
        }
        if (!part.renameTo(into)) throw IOException("Could not keep the file.")
    }
}

private suspend fun Call.await(): Response = suspendCancellableCoroutine { wait ->
    wait.invokeOnCancellation { cancel() }
    enqueue(object : Callback {
        override fun onResponse(call: Call, response: Response) = wait.resume(response) { _, r, _ -> r.close() }

        override fun onFailure(call: Call, e: IOException) {
            if (!wait.isCancelled) wait.resumeWithException(e)
        }
    })
}
