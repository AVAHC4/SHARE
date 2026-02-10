package com.swiftdrop.app.ui.theme

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext

private val SwiftBlue = Color(0xFF2196F3)
private val SwiftBlueDark = Color(0xFF90CAF9)
private val SwiftTeal = Color(0xFF00BCD4)
private val SwiftTealDark = Color(0xFF80DEEA)

private val LightColors = lightColorScheme(
    primary = SwiftBlue,
    secondary = SwiftTeal,
    tertiary = Color(0xFF4CAF50),
    onPrimary = Color.White,
    onSecondary = Color.White,
    surface = Color(0xFFFDFDFD),
    onSurface = Color(0xFF1C1B1F),
    surfaceVariant = Color(0xFFE7E0EC),
    onSurfaceVariant = Color(0xFF49454F),
    error = Color(0xFFB3261E),
)

private val DarkColors = darkColorScheme(
    primary = SwiftBlueDark,
    secondary = SwiftTealDark,
    tertiary = Color(0xFF81C784),
    onPrimary = Color(0xFF003258),
    onSecondary = Color(0xFF003737),
    surface = Color(0xFF1C1B1F),
    onSurface = Color(0xFFE6E1E5),
    surfaceVariant = Color(0xFF49454F),
    onSurfaceVariant = Color(0xFFCAC4D0),
    error = Color(0xFFF2B8B5),
)

@Composable
fun SwiftDropTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    dynamicColor: Boolean = true,
    content: @Composable () -> Unit
) {
    val colorScheme = when {
        dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S -> {
            val context = LocalContext.current
            if (darkTheme) dynamicDarkColorScheme(context)
            else dynamicLightColorScheme(context)
        }
        darkTheme -> DarkColors
        else -> LightColors
    }

    MaterialTheme(
        colorScheme = colorScheme,
        typography = Typography(),
        content = content
    )
}
