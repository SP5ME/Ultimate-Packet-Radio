@file:Suppress("DEPRECATION")
package pl.sp5me.upr.pocket

import android.annotation.SuppressLint
import android.bluetooth.*
import android.bluetooth.le.*
import android.content.Context
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.platform.LocalContext
import kotlinx.coroutines.delay
import java.util.UUID
import java.util.concurrent.*

private fun uuid(short: String) = UUID.fromString("0000$short-0000-1000-8000-00805f9b34fb")

@SuppressLint("MissingPermission")
internal class Ferrite(private val context: Context, private val device: BluetoothDevice) :
    BluetoothGattCallback(), BlePort {
    private val ready = CountDownLatch(1)
    private val written = Semaphore(0)
    private val packets = ArrayBlockingQueue<ByteArray>(256)
    @Volatile private var failure: String? = null
    private var gatt: BluetoothGatt? = null
    private lateinit var data: BluetoothGattCharacteristic

    private fun fail(reason: String) {
        failure = reason
        ready.countDown()
        written.release()
    }
    private fun checkLink() { failure?.let { error(it) } }

    override fun open() {
        synchronized(this) {
            checkLink()
            gatt = checkNotNull(device.connectGatt(context,false,this,BluetoothDevice.TRANSPORT_LE))
        }
        check(ready.await(18,TimeUnit.SECONDS)) { "Brak odpowiedzi BLE" }
        checkLink()
    }
    override fun onConnectionStateChange(g: BluetoothGatt, status: Int, state: Int) {
        if (status != 0 || state == BluetoothProfile.STATE_DISCONNECTED) fail("Rozłączono BLE ($status)")
        else if (state == BluetoothProfile.STATE_CONNECTED)
            runCatching { check(g.discoverServices()) }.onFailure { fail("Błąd wykrywania GATT") }
    }
    override fun onServicesDiscovered(g: BluetoothGatt, status: Int) {
        runCatching {
            check(status == 0)
            data = checkNotNull(g.getService(uuid("ffe0"))?.getCharacteristic(uuid("ffe1")))
            val flags = data.properties
            check(flags and 12 != 0 && flags and 48 != 0)
            data.writeType = if (flags and 4 != 0) BluetoothGattCharacteristic.WRITE_TYPE_NO_RESPONSE
                else BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT
            check(g.setCharacteristicNotification(data,true))
            val cccd = checkNotNull(data.getDescriptor(uuid("2902")))
            cccd.value = if (flags and 16 != 0) BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE
                else BluetoothGattDescriptor.ENABLE_INDICATION_VALUE
            check(g.writeDescriptor(cccd))
        }.onFailure { fail("Sprawdź profil Ferrite FFE0/FFE1 i tryb KISS") }
    }
    override fun onDescriptorWrite(g: BluetoothGatt,d: BluetoothGattDescriptor,status: Int) {
        if (status == 0) ready.countDown() else fail("Subskrypcja BLE ($status)")
    }
    override fun onCharacteristicChanged(g: BluetoothGatt,c: BluetoothGattCharacteristic) {
        c.value?.let { onCharacteristicChanged(g,c,it) }
    }
    override fun onCharacteristicChanged(g: BluetoothGatt,c: BluetoothGattCharacteristic,value: ByteArray) {
        if (c.uuid == uuid("ffe1") && !packets.offer(value.copyOf())) fail("Przepełnienie BLE")
    }
    override fun onCharacteristicWrite(g: BluetoothGatt,c: BluetoothGattCharacteristic,status: Int) {
        if (status == 0) written.release() else fail("Zapis BLE ($status)")
    }
    override fun read(buffer: ByteArray): Int {
        checkLink()
        val packet = packets.poll(150,TimeUnit.MILLISECONDS) ?: return 0
        packet.copyInto(buffer)
        return packet.size
    }
    override fun write(data: ByteArray) {
        for (start in data.indices step 20) {
            checkLink()
            this.data.value = data.copyOfRange(start,minOf(start+20,data.size))
            check(gatt?.writeCharacteristic(this.data) == true) { "Błąd zapisu BLE" }
            check(written.tryAcquire(5,TimeUnit.SECONDS)) { "Timeout zapisu BLE" }
            checkLink()
            Thread.sleep(25)
        }
    }
    @Synchronized override fun close() {
        fail("Zamknięto BLE")
        runCatching { gatt?.disconnect() }
        runCatching { gatt?.close() }
        gatt = null
    }
}

@SuppressLint("MissingPermission")
@Composable internal fun FerritePicker(enabled: Boolean, lastAddress: String = "", connect: (BlePort, String)->Unit) {
    val context = LocalContext.current.applicationContext
    val devices = remember { mutableStateMapOf<String,BluetoothDevice>() }
    var scanning by remember { mutableStateOf(false) }
    var hint by remember { mutableStateOf("Wybierz radiotelefon z aktywnym KISS BLE") }
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) {
        if (it.values.all { ok -> ok }) scanning = true else hint="Brak uprawnień BLE"
    }
    Button(enabled=enabled && !scanning,onClick={
        launcher.launch(if(Build.VERSION.SDK_INT>=31) arrayOf("android.permission.BLUETOOTH_SCAN","android.permission.BLUETOOTH_CONNECT")
            else arrayOf("android.permission.ACCESS_FINE_LOCATION"))
    }) { Text(if(scanning) "Szukam…" else "Szukaj Ferrite BLE") }
    if (lastAddress.isNotBlank()) Text("Ostatnie urządzenie BLE: $lastAddress")
    Text(hint)
    if (scanning) {
        DisposableEffect(Unit) {
            devices.clear()
            val callback = object: ScanCallback() {
                override fun onScanResult(type:Int,result:ScanResult) {
                    if(scanning && devices.size<100) devices[result.device.address]=result.device
                }
                override fun onScanFailed(code:Int) { hint="Błąd skanowania ($code)"; scanning=false }
            }
            val scanner = runCatching {
                val adapter = context.getSystemService(BluetoothManager::class.java)?.adapter
                checkNotNull(adapter?.bluetoothLeScanner).also { it.startScan(callback) }
            }.getOrNull()
            if(scanner==null) { hint="Włącz Bluetooth"; scanning=false }
            else hint="Dotknij swojego radia, aby połączyć"
            onDispose { runCatching { scanner?.stopScan(callback) }; Unit }
        }
        LaunchedEffect(Unit) {
            delay(12000)
            scanning=false
            if(devices.isEmpty()) hint="Nie znaleziono urządzeń. Sprawdź BLE i dostępność radia."
        }
    }
    devices.forEach { (mac,device) ->
        TextButton(enabled=enabled,onClick={ scanning=false; connect(Ferrite(context,device), mac) }) {
            Text((runCatching { device.name }.getOrNull() ?: "BLE")+" · "+mac)
        }
    }
}
