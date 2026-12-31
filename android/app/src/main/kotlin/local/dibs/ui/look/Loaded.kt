package local.dibs.ui.look

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.produceState
import java.io.IOException
import kotlinx.serialization.SerializationException
import local.dibs.data.Hub
import local.dibs.data.Refused
import local.dibs.data.shapes.json

/** Something asked from the PC: not here yet, here, or a reason why not. */
data class Loaded<T>(val path: String, val it: T? = null, val problem: String? = null)

/** Asked again when one of `keys` changes. The old answer stays up meanwhile. */
@Composable
inline fun <reified T> loaded(hub: Hub, path: String, vararg keys: Any?): State<Loaded<T>> = produceState(Loaded(path), path, *keys) {
    val before = value.takeIf { it.path == path } ?: Loaded(path)
    value = before
    value = try {
        Loaded(path, json.decodeFromString<T>(hub.ask(path)))
    } catch (e: IOException) {
        before.copy(problem = "Can't reach your PC right now.")
    } catch (e: Refused) {
        before.copy(problem = e.message)
    } catch (e: SerializationException) {
        before.copy(problem = "This phone and your PC have different versions of dibs. Update both.")
    }
}
