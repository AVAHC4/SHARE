package com.swiftdrop.app.viewmodel

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.swiftdrop.app.core.SwiftDropCore
import com.swiftdrop.app.discovery.NsdDiscoveryManager
import com.swiftdrop.app.discovery.NsdDiscoveryManager.DiscoveredDevice
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.*
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * Main ViewModel for SwiftDrop — manages discovery, pairing, and transfers.
 */
class MainViewModel(application: Application) : AndroidViewModel(application) {

    // ── State ──────────────────────────────────────────────────────────

    private val _uiState = MutableStateFlow(SwiftDropUiState())
    val uiState: StateFlow<SwiftDropUiState> = _uiState.asStateFlow()

    private val discoveryManager = NsdDiscoveryManager(application)
    private var engineHandle: Long = 0L

    // ── Lifecycle ──────────────────────────────────────────────────────

    init {
        // Initialize the Rust engine
        viewModelScope.launch(Dispatchers.IO) {
            try {
                engineHandle = SwiftDropCore.engineNew(
                    android.os.Build.MODEL ?: "Android Device"
                )
                val deviceId = SwiftDropCore.deviceId(engineHandle)
                _uiState.update { it.copy(
                    deviceId = deviceId,
                    status = ConnectionStatus.IDLE
                )}
            } catch (e: UnsatisfiedLinkError) {
                // Rust library not yet compiled — show dev mode
                _uiState.update { it.copy(
                    status = ConnectionStatus.ERROR,
                    errorMessage = "Rust core library not loaded (dev mode)"
                )}
            }
        }
    }

    override fun onCleared() {
        super.onCleared()
        discoveryManager.stop()
        if (engineHandle != 0L) {
            SwiftDropCore.engineFree(engineHandle)
        }
    }

    // ── Discovery ──────────────────────────────────────────────────────

    fun startDiscovery() {
        _uiState.update { it.copy(status = ConnectionStatus.DISCOVERING) }

        // Register our service so other devices can find us
        val deviceId = _uiState.value.deviceId
        val deviceName = android.os.Build.MODEL ?: "Android Device"
        discoveryManager.registerService(
            deviceId = deviceId,
            deviceName = deviceName,
            quicPort = 42069,
            tcpPort = 42070
        )

        // Start browsing for other devices
        discoveryManager.startDiscovery()

        viewModelScope.launch {
            discoveryManager.discoveredDevices.collect { devices ->
                _uiState.update { it.copy(discoveredDevices = devices) }
            }
        }
    }

    fun stopDiscovery() {
        discoveryManager.stop()
        _uiState.update { it.copy(status = ConnectionStatus.IDLE) }
    }

    // ── Connection ─────────────────────────────────────────────────────

    fun connectToDevice(device: DiscoveredDevice) {
        _uiState.update { it.copy(
            status = ConnectionStatus.CONNECTING,
            connectedDevice = device
        )}

        viewModelScope.launch(Dispatchers.IO) {
            // In production: initiate QUIC connection + pairing
            _uiState.update { it.copy(status = ConnectionStatus.CONNECTED) }
        }
    }

    fun disconnect() {
        _uiState.update { it.copy(
            status = ConnectionStatus.IDLE,
            connectedDevice = null
        )}
    }

    // ── Transfer ───────────────────────────────────────────────────────

    fun sendFile(filePath: String) {
        val device = _uiState.value.connectedDevice ?: return

        _uiState.update { it.copy(
            transferState = TransferUiState(
                isActive = true,
                direction = "Sending",
                fileName = filePath.substringAfterLast("/"),
                progress = 0f,
                throughputMbps = 0.0,
                etaSeconds = 0.0
            )
        )}

        viewModelScope.launch(Dispatchers.IO) {
            try {
                val peerAddr = "${device.host}:${device.port}"
                val progressCallback = object : SwiftDropCore.TransferProgressCallback {
                    override fun onProgress(
                        totalBytes: Long,
                        bytesTransferred: Long,
                        totalFiles: Int,
                        filesTransferred: Int,
                        currentFile: String,
                        throughputMbps: Double,
                        etaSeconds: Double,
                        state: String
                    ) {
                        val progress = if (totalBytes > 0) {
                            bytesTransferred.toFloat() / totalBytes.toFloat()
                        } else 0f

                        _uiState.update { it.copy(
                            transferState = it.transferState?.copy(
                                progress = progress,
                                throughputMbps = throughputMbps,
                                etaSeconds = etaSeconds,
                                bytesTransferred = bytesTransferred,
                                totalBytes = totalBytes,
                                filesTransferred = filesTransferred,
                                totalFiles = totalFiles,
                                currentFile = currentFile
                            )
                        )}
                    }
                }

                SwiftDropCore.sendFile(engineHandle, peerAddr, filePath, progressCallback)

                _uiState.update { it.copy(
                    transferState = it.transferState?.copy(
                        isActive = false,
                        progress = 1f
                    )
                )}
            } catch (e: Exception) {
                _uiState.update { it.copy(
                    transferState = it.transferState?.copy(isActive = false),
                    errorMessage = "Transfer failed: ${e.message}"
                )}
            }
        }
    }

    fun cancelTransfer() {
        // In production: signal cancellation to the Rust core
        _uiState.update { it.copy(
            transferState = null
        )}
    }

    // ── Benchmark ──────────────────────────────────────────────────────

    fun runBenchmark() {
        val device = _uiState.value.connectedDevice ?: return

        viewModelScope.launch(Dispatchers.IO) {
            try {
                val peerAddr = "${device.host}:${device.port}"
                val result = SwiftDropCore.benchmarkRaw(
                    engineHandle, peerAddr, 1_073_741_824L // 1 GB
                )
                _uiState.update { it.copy(benchmarkResult = result) }
            } catch (e: Exception) {
                _uiState.update { it.copy(
                    errorMessage = "Benchmark failed: ${e.message}"
                )}
            }
        }
    }
}

// ── UI State ───────────────────────────────────────────────────────────

data class SwiftDropUiState(
    val deviceId: String = "",
    val status: ConnectionStatus = ConnectionStatus.IDLE,
    val discoveredDevices: List<DiscoveredDevice> = emptyList(),
    val connectedDevice: DiscoveredDevice? = null,
    val transferState: TransferUiState? = null,
    val benchmarkResult: String? = null,
    val errorMessage: String? = null
)

enum class ConnectionStatus {
    IDLE, DISCOVERING, CONNECTING, CONNECTED, ERROR
}

data class TransferUiState(
    val isActive: Boolean = false,
    val direction: String = "",
    val fileName: String = "",
    val progress: Float = 0f,
    val throughputMbps: Double = 0.0,
    val etaSeconds: Double = 0.0,
    val bytesTransferred: Long = 0,
    val totalBytes: Long = 0,
    val filesTransferred: Int = 0,
    val totalFiles: Int = 0,
    val currentFile: String = ""
)
