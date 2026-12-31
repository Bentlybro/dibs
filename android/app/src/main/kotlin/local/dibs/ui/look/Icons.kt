package local.dibs.ui.look

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.unit.dp

/** Icons drawn with lines, on a 24 by 24 grid. */
object Icons {
    val Send = icon("M12 20V4M5 11l7-7 7 7")
    val Plus = icon("M12 5v14M5 12h14")
    val Close = icon("M6 6l12 12M18 6L6 18")
    val Back = icon("M15 5l-7 7 7 7")
    val Down = icon("M6 9l6 6 6-6")
    val Right = icon("M9 6l6 6-6 6")
    val Picture = icon("M5 4h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM4 16l5-5 4 4 2-2 5 5M15 8.5v.01")
    val Camera = icon("M4 8h4l1.5-3h5L16 8h4v11H4zM12 16.5a3.2 3.2 0 1 0 0-6.4 3.2 3.2 0 0 0 0 6.4z")
    val Mic = icon("M12 3a3 3 0 0 1 3 3v5a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3zM6 11a6 6 0 0 0 12 0M12 17v4")
    val Sliders = icon("M4 7h10M18 7h2M16 5v4M4 12h2M10 12h10M8 10v4M4 17h8M16 17h4M14 15v4")
    val Play = icon("M8 5l11 7-11 7z")
    val Pause = icon("M8 5v14M16 5v14")

    val Check = icon("M5 13l4 4L19 7")
    val Chat = icon("M5 5h14a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-7l-5 4v-4H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z")
    val More = icon("M5 12v.01M12 12v.01M19 12v.01")
    val Grow = icon("M14 4h6v6M20 4l-7 7M10 20H4v-6M4 20l7-7")
    val Shrink = icon("M20 10h-6V4M14 10l6-6M4 14h6v6M10 14l-6 6")
    val Cube = icon("M12 3l8 4.5v9L12 21l-8-4.5v-9zM4 7.5l8 4.5 8-4.5M12 12v9")
    val Folder = icon("M4 6a1 1 0 0 1 1-1h4l2 2.5h8a1 1 0 0 1 1 1V18a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1z")
    val Search = icon("M11 5a6 6 0 1 0 0 12 6 6 0 0 0 0-12zM15.5 15.5L20 20")
    val Download = icon("M12 4v11M7 11l5 5 5-5M5 20h14")

    private fun icon(path: String) = ImageVector.Builder(defaultWidth = 24.dp, defaultHeight = 24.dp, viewportWidth = 24f, viewportHeight = 24f)
        .addPath(
            pathData = addPathNodes(path),
            stroke = SolidColor(Color.White),
            strokeLineWidth = 2f,
            strokeLineCap = StrokeCap.Round,
            strokeLineJoin = StrokeJoin.Round,
        )
        .build()
}
