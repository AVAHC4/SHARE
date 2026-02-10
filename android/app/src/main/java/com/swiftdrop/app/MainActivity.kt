package com.swiftdrop.app

import android.os.Bundle
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.ui.Modifier
import com.swiftdrop.app.ui.SwiftDropApp
import com.swiftdrop.app.ui.theme.SwiftDropTheme

/**
 * Main activity for SwiftDrop Android app.
 *
 * Responsibilities:
 * - Set up Compose UI
 * - Handle SEND intents from other apps
 * - Keep screen awake during transfers
 * - Request runtime permissions
 */
class MainActivity : ComponentActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        setContent {
            SwiftDropTheme {
                Surface(
                    modifier = Modifier.fillMaxSize(),
                    color = MaterialTheme.colorScheme.background
                ) {
                    SwiftDropApp()
                }
            }
        }
    }

    /**
     * Keep screen awake during active transfers.
     */
    fun setKeepScreenOn(enabled: Boolean) {
        if (enabled) {
            window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        } else {
            window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        }
    }
}
