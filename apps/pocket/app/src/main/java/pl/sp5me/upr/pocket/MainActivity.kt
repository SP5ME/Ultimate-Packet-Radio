package pl.sp5me.upr.pocket

import android.os.Bundle
import android.os.Handler
import android.os.Looper
import java.net.Socket
import java.io.OutputStream
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

private val Background = Color(0xFF0B110E)
private val Surface = Color(0xFF141E18)
private val Lime = Color(0xFF9BE564)

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) { super.onCreate(savedInstanceState); setContent { PocketApp() } }
}

private class KissTcpClient(private val onFrame: (ByteArray) -> Unit, private val onState: (String) -> Unit) {
    @Volatile private var socket: Socket? = null
    private var output: OutputStream? = null
    fun connect(host: String, port: Int) {
        Thread {
            try {
                onState("Łączenie…")
                val s = Socket(host, port); socket = s; output = s.getOutputStream(); onState("Połączono")
                val input = s.getInputStream(); val frame = ArrayList<Byte>(); var escaped = false
                while (!s.isClosed) { val b = input.read(); if (b < 0) break
                    if (b == 0xC0) { if (frame.isNotEmpty()) { onFrame(frame.toByteArray()); frame.clear() }; escaped = false }
                    else if (b == 0xDB) escaped = true
                    else { frame.add(if (escaped) if (b == 0xDC) 0xC0.toByte() else 0xDB.toByte() else b.toByte()); escaped = false }
                }
                onState("Rozłączono")
            } catch (e: Exception) { onState("Błąd: ${e.message ?: "połączenia"}") }
        }.start()
    }
    fun send(payload: ByteArray) { output?.let { out -> synchronized(out) { out.write(0xC0); payload.forEach { b -> when (b.toInt() and 255) { 0xC0 -> { out.write(0xDB); out.write(0xDC) }; 0xDB -> { out.write(0xDB); out.write(0xDD) }; else -> out.write(b.toInt() and 255) } }; out.write(0xC0); out.flush() } } }
    fun close() { try { socket?.close() } catch (_: Exception) {} }
}

private fun ax25Address(call: String, last: Boolean): ByteArray {
    val parts = call.uppercase().split("-"); val name = parts[0].padEnd(6, ' ').take(6); val ssid = parts.getOrNull(1)?.toIntOrNull()?.coerceIn(0, 15) ?: 0
    val out = name.map { (it.code shl 1).toByte() }.toMutableList(); repeat(6 - out.size) { out.add(0x40) }
    out.add((0x60 or (ssid shl 1) or if (last) 1 else 0).toByte()); return out.toByteArray()
}
private fun ax25Ui(source: String, destination: String, text: String): ByteArray =
    ax25Address(destination, false) + ax25Address(source, true) + byteArrayOf(0x03, 0xF0.toByte()) + text.toByteArray(Charsets.UTF_8)

private class PocketState {
    var client: KissTcpClient? = null
    var connected by mutableStateOf(false)
    var status by mutableStateOf("Niepołączono")
    var source by mutableStateOf("SP5ME-1")
    fun connect(host: String, port: Int) { client?.close(); client = KissTcpClient({}, { s -> status = s; connected = s == "Połączono" }); client?.connect(host, port) }
    fun send(destination: String, message: String) { client?.send(byteArrayOf(0) + ax25Ui(source, destination, message)) }
}

@Composable fun PocketApp() {
    var tab by remember { mutableStateOf("Rozmowy") }
    var selected by remember { mutableStateOf<String?>(null) }
    val state = remember { PocketState() }
    MaterialTheme(colorScheme = darkColorScheme(primary = Lime, background = Background, surface = Surface)) {
        Column(Modifier.fillMaxSize().background(Background).safeDrawingPadding()) {
          Box(Modifier.weight(1f).fillMaxWidth()) {
            if (selected != null) Conversation(selected!!, state) { selected = null } else when (tab) {
                "Rozmowy" -> Conversations { selected = it }
                "MHeard" -> MHeard()
                "Monitor" -> Monitor()
                else -> Settings(state)
            }
          }
            NavigationBar(containerColor = Surface, windowInsets = WindowInsets(0, 0, 0, 0)) {
                listOf("Rozmowy", "MHeard", "Monitor", "Ustawienia").forEach { item ->
                    NavigationBarItem(selected = tab == item && selected == null, onClick = { selected = null; tab = item }, icon = { Text(if (item == "Rozmowy") "✉" else if (item == "MHeard") "◉" else if (item == "Monitor") "≡" else "⚙") }, label = { Text(item) })
                }
            }
        }
    }
}

@Composable private fun Header(title: String, subtitle: String? = null, back: (() -> Unit)? = null) {
    Row(Modifier.fillMaxWidth().padding(18.dp), verticalAlignment = Alignment.CenterVertically) {
        if (back != null) Text("‹", color = Lime, fontSize = 34.sp, modifier = Modifier.clickable { back() }.padding(end = 12.dp))
        if (back == null) androidx.compose.foundation.Image(painterResource(R.drawable.upr_pocket_icon), "UPR", Modifier.size(42.dp).padding(end = 10.dp))
        Column { Text(title, color = Color.White, fontSize = 23.sp, fontWeight = FontWeight.Bold); subtitle?.let { Text(it, color = Lime, fontSize = 13.sp) } }
    }
}

@Composable private fun Conversations(open: (String) -> Unit) {
    Column { Header("UPR Pocket", "Tryb demonstracyjny · bez połączenia z TNC")
        Text("  Szukaj stacji", color = Color.Gray, modifier = Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 8.dp))
        val sessions = listOf("SR5DDD" to "WAWNOD> BBS CHAT DX CONNECT", "SP5KIL-9" to "Dzięki za łączność! 73", "SQ5FBI-1" to "Do usłyszenia!", "SR5DDD-8" to "Welcome to BBS")
        LazyColumn(Modifier.weight(1f)) { items(sessions) { (call, message) -> Card(Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 5.dp).clickable { open(call) }, colors = CardDefaults.cardColors(Surface)) { Row(Modifier.padding(16.dp), verticalAlignment = Alignment.CenterVertically) { Text("●", color = Lime, modifier = Modifier.padding(end = 14.dp)); Column(Modifier.weight(1f)) { Text(call, color = Color.White, fontWeight = FontWeight.Bold); Text(message, color = Color.LightGray, maxLines = 1) }; Text("✓✓", color = Lime) } } } }
    }
}

@Composable private fun Conversation(call: String, state: PocketState, back: () -> Unit) {
    var message by remember { mutableStateOf("") }
    Column { Header(call, "● Connected · KISS", back); LazyColumn(Modifier.weight(1f).padding(horizontal = 12.dp)) { item { Bubble("Połączono z $call", false) } }
        Row(Modifier.fillMaxWidth().padding(8.dp), verticalAlignment = Alignment.CenterVertically) {
            OutlinedTextField(value = message, onValueChange = { message = it }, placeholder = { Text("Wiadomość...") }, modifier = Modifier.weight(1f), maxLines = 4)
            TextButton(onClick = { if (message.isNotBlank() && state.connected) { state.send(call, message); message = "" } }) { Text("➤", color = Lime, fontSize = 22.sp) }
        }
    }
}
@Composable private fun Bubble(text: String, own: Boolean) { Row(Modifier.fillMaxWidth(), horizontalArrangement = if (own) Arrangement.End else Arrangement.Start) { Surface(color = if (own) Color(0xFF263B27) else Surface, shape = RoundedCornerShape(14.dp), modifier = Modifier.padding(4.dp)) { Text(text, color = Color.White, modifier = Modifier.padding(12.dp)) } } }
@Composable private fun MHeard() { Column { Header("MHeard", "Ostatnie stacje radiowe"); LazyColumn { items(listOf("SR5DDD" to "2 min temu", "SP5KIL-9" to "8 min temu", "SQ5FBI-1" to "12 min temu")) { (call, age) -> ListRow(call, age) } } } }
@Composable private fun Monitor() { Column { Header("Monitor", "Ruch AX.25 i KISS"); Text("Połącz TNC w Ustawieniach, aby odbierać ramki.", color = Color.Gray, modifier = Modifier.padding(18.dp)); LazyColumn { items(listOf("14:32:10  SR5DDD > SP5ME-1  I  69 bytes", "14:32:08  SP5ME-1 > SR5DDD  RR  0 bytes")) { ListRow(it, "") } } } }
@Composable private fun ListRow(title: String, subtitle: String) { Row(Modifier.fillMaxWidth().padding(16.dp), verticalAlignment = Alignment.CenterVertically) { Text("●", color = Lime, modifier = Modifier.padding(end = 14.dp)); Column { Text(title, color = Color.White); if (subtitle.isNotBlank()) Text(subtitle, color = Color.Gray) } } }
@Composable private fun Settings(state: PocketState) {
    var host by remember { mutableStateOf("") }; var port by remember { mutableStateOf("8001") }
    Column(Modifier.fillMaxSize()) { Header("Ustawienia", "UPR Pocket · test KISS TCP/IP")
        SettingSection("Stacja") { ListRow("Znak stacji", "SP5ME-1"); ListRow("Kanał KISS", "0") }
        SettingSection("KISS TCP/IP") {
            OutlinedTextField(host, { host = it }, label = { Text("Adres TNC") }, placeholder = { Text("192.168.1.10") }, singleLine = true, modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 4.dp))
            OutlinedTextField(port, { port = it.filter(Char::isDigit) }, label = { Text("Port") }, singleLine = true, modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 4.dp))
            Row(Modifier.padding(16.dp), verticalAlignment = Alignment.CenterVertically) { Button(onClick = { state.connect(host.trim(), port.toIntOrNull() ?: 8001) }, enabled = host.isNotBlank()) { Text("Połącz") }; Spacer(Modifier.width(12.dp)); Text(state.status, color = if (state.connected) Lime else Color.LightGray) }
        }
        SettingSection("Aplikacja") { ListRow("Monitor ramek", "Aktywny po połączeniu"); ListRow("Tryb", "Testowy") }
    }
}
@Composable private fun SettingSection(title: String, content: @Composable ColumnScope.() -> Unit) { Text(title, color = Lime, fontWeight = FontWeight.Bold, modifier = Modifier.padding(start = 18.dp, top = 14.dp, bottom = 4.dp)); Column(Modifier.padding(horizontal = 10.dp), content = content) }
