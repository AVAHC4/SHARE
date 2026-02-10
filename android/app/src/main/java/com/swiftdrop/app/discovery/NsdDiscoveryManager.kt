package com.swiftdrop.app.discovery

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.net.wifi.WifiManager
import android.util.Log
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

/**
 * mDNS/NSD discovery manager for finding SwiftDrop peers on the local network.
 *
 * Uses Android's NsdManager for service registration and browsing.
 * Service type: _swiftdrop._tcp.
 */
class NsdDiscoveryManager(private val context: Context) {

    companion object {
        private const val TAG = "NsdDiscovery"
        private const val SERVICE_TYPE = "_swiftdrop._tcp."
    }

    private val nsdManager: NsdManager by lazy {
        context.getSystemService(Context.NSD_SERVICE) as NsdManager
    }

    private val multicastLock: WifiManager.MulticastLock by lazy {
        val wifiManager = context.applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager
        wifiManager.createMulticastLock("SwiftDropMdns").apply {
            setReferenceCounted(true)
        }
    }

    private val _discoveredDevices = MutableStateFlow<List<DiscoveredDevice>>(emptyList())
    val discoveredDevices: StateFlow<List<DiscoveredDevice>> = _discoveredDevices.asStateFlow()

    private var discoveryListener: NsdManager.DiscoveryListener? = null
    private var registrationListener: NsdManager.RegistrationListener? = null
    private var isDiscovering = false
    private var ownDeviceId: String = ""

    data class DiscoveredDevice(
        val deviceId: String,
        val deviceName: String,
        val host: String,
        val port: Int,
        val tcpPort: Int,
        val capabilities: List<String>,
        val status: String,
        val isHotspot: Boolean = false
    )

    /**
     * Register our device on the network.
     */
    fun registerService(
        deviceId: String,
        deviceName: String,
        quicPort: Int,
        tcpPort: Int
    ) {
        ownDeviceId = deviceId
        val serviceInfo = NsdServiceInfo().apply {
            serviceName = deviceName
            serviceType = SERVICE_TYPE
            port = quicPort
            setAttribute("v", "1")
            setAttribute("id", deviceId)
            setAttribute("name", deviceName)
            setAttribute("port", quicPort.toString())
            setAttribute("tcp", tcpPort.toString())
            setAttribute("cap", "quic,tcp")
            setAttribute("status", "idle")
        }

        registrationListener = object : NsdManager.RegistrationListener {
            override fun onServiceRegistered(info: NsdServiceInfo) {
                Log.i(TAG, "Service registered: ${info.serviceName}")
            }

            override fun onRegistrationFailed(info: NsdServiceInfo, errorCode: Int) {
                Log.e(TAG, "Registration failed: $errorCode")
            }

            override fun onServiceUnregistered(info: NsdServiceInfo) {
                Log.i(TAG, "Service unregistered")
            }

            override fun onUnregistrationFailed(info: NsdServiceInfo, errorCode: Int) {
                Log.e(TAG, "Unregistration failed: $errorCode")
            }
        }

        nsdManager.registerService(serviceInfo, NsdManager.PROTOCOL_DNS_SD, registrationListener)
    }

    /**
     * Start discovering SwiftDrop peers.
     */
    fun startDiscovery() {
        if (isDiscovering) return

        // Acquire multicast lock so mDNS packets are not dropped
        if (!multicastLock.isHeld) {
            multicastLock.acquire()
            Log.d(TAG, "Multicast lock acquired")
        }

        discoveryListener = object : NsdManager.DiscoveryListener {
            override fun onDiscoveryStarted(serviceType: String) {
                Log.i(TAG, "Discovery started for $serviceType")
                isDiscovering = true
            }

            override fun onServiceFound(serviceInfo: NsdServiceInfo) {
                Log.d(TAG, "Service found: ${serviceInfo.serviceName}")
                resolveService(serviceInfo)
            }

            override fun onServiceLost(serviceInfo: NsdServiceInfo) {
                Log.d(TAG, "Service lost: ${serviceInfo.serviceName}")
                val current = _discoveredDevices.value.toMutableList()
                current.removeAll { it.deviceName == serviceInfo.serviceName }
                _discoveredDevices.value = current
            }

            override fun onDiscoveryStopped(serviceType: String) {
                Log.i(TAG, "Discovery stopped")
                isDiscovering = false
            }

            override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) {
                Log.e(TAG, "Start discovery failed: $errorCode")
                isDiscovering = false
            }

            override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) {
                Log.e(TAG, "Stop discovery failed: $errorCode")
            }
        }

        nsdManager.discoverServices(SERVICE_TYPE, NsdManager.PROTOCOL_DNS_SD, discoveryListener)
    }

    private fun resolveService(serviceInfo: NsdServiceInfo) {
        nsdManager.resolveService(serviceInfo, object : NsdManager.ResolveListener {
            override fun onServiceResolved(resolved: NsdServiceInfo) {
                val host = resolved.host?.hostAddress ?: return
                val attrs = resolved.attributes

                val device = DiscoveredDevice(
                    deviceId = attrs["id"]?.let { String(it) } ?: "",
                    deviceName = attrs["name"]?.let { String(it) } ?: resolved.serviceName,
                    host = host,
                    port = resolved.port,
                    tcpPort = attrs["tcp"]?.let { String(it).toIntOrNull() } ?: 42070,
                    capabilities = (attrs["cap"]?.let { String(it) } ?: "quic,tcp")
                        .split(","),
                    status = attrs["status"]?.let { String(it) } ?: "idle"
                )

                // Skip our own service
                if (device.deviceId == ownDeviceId) {
                    Log.d(TAG, "Skipping own device: ${device.deviceName}")
                    return
                }

                val current = _discoveredDevices.value.toMutableList()
                current.removeAll { it.deviceId == device.deviceId }
                current.add(device)
                _discoveredDevices.value = current

                Log.i(TAG, "Resolved: ${device.deviceName} at $host:${device.port}")
            }

            override fun onResolveFailed(serviceInfo: NsdServiceInfo, errorCode: Int) {
                Log.e(TAG, "Resolve failed for ${serviceInfo.serviceName}: $errorCode")
            }
        })
    }

    /**
     * Stop discovery and unregister.
     */
    fun stop() {
        if (isDiscovering) {
            discoveryListener?.let {
                try {
                    nsdManager.stopServiceDiscovery(it)
                } catch (e: Exception) {
                    Log.w(TAG, "Stop discovery error: ${e.message}")
                }
            }
        }
        registrationListener?.let {
            try {
                nsdManager.unregisterService(it)
            } catch (e: Exception) {
                Log.w(TAG, "Unregister error: ${e.message}")
            }
        }
        // Release multicast lock
        if (multicastLock.isHeld) {
            multicastLock.release()
            Log.d(TAG, "Multicast lock released")
        }
    }
}
