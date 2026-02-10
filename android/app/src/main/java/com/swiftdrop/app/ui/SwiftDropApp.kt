package com.swiftdrop.app.ui

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.swiftdrop.app.viewmodel.*

/**
 * Root composable for SwiftDrop.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SwiftDropApp(viewModel: MainViewModel = viewModel()) {
    val uiState by viewModel.uiState.collectAsStateWithLifecycle()

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("SwiftDrop") },
                actions = {
                    if (uiState.status == ConnectionStatus.CONNECTED) {
                        IconButton(onClick = { viewModel.disconnect() }) {
                            Icon(Icons.Default.Close, "Disconnect")
                        }
                    }
                }
            )
        }
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
                .padding(16.dp)
        ) {
            when (uiState.status) {
                ConnectionStatus.IDLE -> IdleScreen(viewModel)
                ConnectionStatus.DISCOVERING -> DiscoveryScreen(uiState, viewModel)
                ConnectionStatus.CONNECTING -> ConnectingScreen()
                ConnectionStatus.CONNECTED -> ConnectedScreen(uiState, viewModel)
                ConnectionStatus.ERROR -> ErrorScreen(uiState, viewModel)
            }
        }
    }
}

@Composable
private fun IdleScreen(viewModel: MainViewModel) {
    Column(
        modifier = Modifier.fillMaxSize(),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center
    ) {
        Icon(
            Icons.Default.Share,
            contentDescription = null,
            modifier = Modifier.size(64.dp),
            tint = MaterialTheme.colorScheme.primary
        )
        Spacer(Modifier.height(16.dp))
        Text(
            "SwiftDrop",
            style = MaterialTheme.typography.headlineLarge,
            fontWeight = FontWeight.Bold
        )
        Text(
            "Fast local file transfer",
            style = MaterialTheme.typography.bodyLarge,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        Spacer(Modifier.height(32.dp))

        Button(
            onClick = { viewModel.startDiscovery() },
            modifier = Modifier.fillMaxWidth(0.7f)
        ) {
            Icon(Icons.Default.Search, null)
            Spacer(Modifier.width(8.dp))
            Text("Find Devices")
        }

        Spacer(Modifier.height(12.dp))

        OutlinedButton(
            onClick = { /* TODO: QR scan */ },
            modifier = Modifier.fillMaxWidth(0.7f)
        ) {
            Icon(Icons.Default.Add, null)
            Spacer(Modifier.width(8.dp))
            Text("Scan QR Code")
        }
    }
}

@Composable
private fun DiscoveryScreen(uiState: SwiftDropUiState, viewModel: MainViewModel) {
    Column(modifier = Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text("Nearby Devices", style = MaterialTheme.typography.titleLarge)
            TextButton(onClick = { viewModel.stopDiscovery() }) {
                Text("Cancel")
            }
        }

        if (uiState.discoveredDevices.isEmpty()) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f),
                contentAlignment = Alignment.Center
            ) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    CircularProgressIndicator()
                    Spacer(Modifier.height(16.dp))
                    Text("Searching for devices...")
                }
            }
        } else {
            LazyColumn(modifier = Modifier.weight(1f)) {
                items(uiState.discoveredDevices) { device ->
                    DeviceCard(device) {
                        viewModel.connectToDevice(device)
                    }
                }
            }
        }
    }
}

@Composable
private fun DeviceCard(
    device: com.swiftdrop.app.discovery.NsdDiscoveryManager.DiscoveredDevice,
    onClick: () -> Unit
) {
    @OptIn(ExperimentalMaterial3Api::class)
    Card(
        onClick = onClick,
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 4.dp)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(16.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Icon(
                Icons.Default.Phone,
                contentDescription = null,
                modifier = Modifier.size(40.dp),
                tint = MaterialTheme.colorScheme.primary
            )
            Spacer(Modifier.width(16.dp))
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    device.deviceName,
                    style = MaterialTheme.typography.titleMedium
                )
                Text(
                    "${device.host}:${device.port}",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
                if (device.isHotspot) {
                    Text(
                        "Direct — Best Speed",
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.tertiary
                    )
                }
            }
            Icon(Icons.Default.ArrowForward, null)
        }
    }
}

@Composable
private fun ConnectingScreen() {
    Box(
        modifier = Modifier.fillMaxSize(),
        contentAlignment = Alignment.Center
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            CircularProgressIndicator()
            Spacer(Modifier.height(16.dp))
            Text("Connecting...")
        }
    }
}

@Composable
private fun ConnectedScreen(uiState: SwiftDropUiState, viewModel: MainViewModel) {
    Column(modifier = Modifier.fillMaxSize()) {
        // Connected device info
        Card(modifier = Modifier.fillMaxWidth()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(16.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Icon(Icons.Default.CheckCircle, null, tint = MaterialTheme.colorScheme.primary)
                Spacer(Modifier.width(12.dp))
                Column {
                    Text("Connected to", style = MaterialTheme.typography.labelMedium)
                    Text(
                        uiState.connectedDevice?.deviceName ?: "Unknown",
                        style = MaterialTheme.typography.titleMedium
                    )
                }
            }
        }

        Spacer(Modifier.height(24.dp))

        // Transfer progress (if active)
        uiState.transferState?.let { transfer ->
            TransferProgressCard(transfer, onCancel = { viewModel.cancelTransfer() })
            Spacer(Modifier.height(16.dp))
        }

        // Actions
        if (uiState.transferState?.isActive != true) {
            Button(
                onClick = { /* TODO: file picker */ },
                modifier = Modifier.fillMaxWidth()
            ) {
                Icon(Icons.Default.Send, null)
                Spacer(Modifier.width(8.dp))
                Text("Send Files")
            }

            Spacer(Modifier.height(8.dp))

            Button(
                onClick = { /* TODO: folder picker */ },
                modifier = Modifier.fillMaxWidth()
            ) {
                Icon(Icons.Default.Create, null)
                Spacer(Modifier.width(8.dp))
                Text("Send Folder")
            }

            Spacer(Modifier.height(8.dp))

            OutlinedButton(
                onClick = { viewModel.runBenchmark() },
                modifier = Modifier.fillMaxWidth()
            ) {
                Icon(Icons.Default.PlayArrow, null)
                Spacer(Modifier.width(8.dp))
                Text("Run Benchmark")
            }
        }

        // Benchmark result
        uiState.benchmarkResult?.let { result ->
            Spacer(Modifier.height(16.dp))
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Text("Benchmark Result", style = MaterialTheme.typography.titleMedium)
                    Spacer(Modifier.height(8.dp))
                    Text(result, style = MaterialTheme.typography.bodySmall)
                }
            }
        }
    }
}

@Composable
private fun TransferProgressCard(
    transfer: TransferUiState,
    onCancel: () -> Unit
) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(transfer.direction, style = MaterialTheme.typography.titleMedium)
                IconButton(onClick = onCancel, modifier = Modifier.size(24.dp)) {
                    Icon(Icons.Default.Close, "Cancel")
                }
            }
            Spacer(Modifier.height(8.dp))

            Text(transfer.currentFile.ifEmpty { transfer.fileName })

            Spacer(Modifier.height(8.dp))
            LinearProgressIndicator(
                progress = transfer.progress,
                modifier = Modifier.fillMaxWidth(),
            )
            Spacer(Modifier.height(8.dp))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(
                    "${formatBytes(transfer.bytesTransferred)} / ${formatBytes(transfer.totalBytes)}",
                    style = MaterialTheme.typography.bodySmall
                )
                Text(
                    "${String.format("%.1f", transfer.throughputMbps)} Mbps",
                    style = MaterialTheme.typography.bodySmall
                )
            }

            if (transfer.totalFiles > 1) {
                Text(
                    "Files: ${transfer.filesTransferred}/${transfer.totalFiles}",
                    style = MaterialTheme.typography.bodySmall
                )
            }

            if (transfer.etaSeconds > 0) {
                Text(
                    "ETA: ${formatDuration(transfer.etaSeconds)}",
                    style = MaterialTheme.typography.bodySmall
                )
            }
        }
    }
}

@Composable
private fun ErrorScreen(uiState: SwiftDropUiState, viewModel: MainViewModel) {
    Box(
        modifier = Modifier.fillMaxSize(),
        contentAlignment = Alignment.Center
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Icon(
                Icons.Default.Warning,
                null,
                modifier = Modifier.size(48.dp),
                tint = MaterialTheme.colorScheme.error
            )
            Spacer(Modifier.height(16.dp))
            Text(uiState.errorMessage ?: "Unknown error")
            Spacer(Modifier.height(16.dp))
            Button(onClick = { viewModel.startDiscovery() }) {
                Text("Retry")
            }
        }
    }
}

// ── Utilities ──────────────────────────────────────────────────────────

private fun formatBytes(bytes: Long): String {
    return when {
        bytes >= 1_073_741_824 -> String.format("%.1f GB", bytes / 1_073_741_824.0)
        bytes >= 1_048_576 -> String.format("%.1f MB", bytes / 1_048_576.0)
        bytes >= 1024 -> String.format("%.1f KB", bytes / 1024.0)
        else -> "$bytes B"
    }
}

private fun formatDuration(seconds: Double): String {
    val mins = (seconds / 60).toInt()
    val secs = (seconds % 60).toInt()
    return if (mins > 0) "${mins}m ${secs}s" else "${secs}s"
}
