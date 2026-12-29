package pl.sp5me.upr.pocket

import android.os.Bundle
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

@Composable fun PocketApp() {
    var tab by remember { mutableStateOf("Rozmowy") }
    var selected by remember { mutableStateOf<String?>(null) }
    MaterialTheme(colorScheme = darkColorScheme(primary = Lime, background = Background, surface = Surface)) {
        Column(Modifier.fillMaxSize().background(Background).safeDrawingPadding()) {
          Box(Modifier.weight(1f).fillMaxWidth()) {
            if (selected != null) Conversation(selected!!) { selected = null } else when (tab) {
                "Rozmowy" -> Conversations { selected = it }
                "MHeard" -> MHeard()
                "Monitor" -> Monitor()
                else -> Settings()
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

@Composable private fun Conversation(call: String, back: () -> Unit) {
    Column { Header(call, "● Connected · KISS", back); LazyColumn(Modifier.weight(1f).padding(horizontal = 12.dp)) { item { Bubble("Welcome to WAWNOD\nBBS CHAT DX CONNECT", false); Bubble("Heard List for Port 1\nSP5ME-1    00:01:23\nSQ5FBI-1   00:02:45", false); Bubble("MH 1", true) } }; OutlinedTextField(value = "", onValueChange = {}, placeholder = { Text("Wiadomość...") }, modifier = Modifier.fillMaxWidth().padding(12.dp), trailingIcon = { Text("➤", color = Lime, fontSize = 22.sp) }) }
}
@Composable private fun Bubble(text: String, own: Boolean) { Row(Modifier.fillMaxWidth(), horizontalArrangement = if (own) Arrangement.End else Arrangement.Start) { Surface(color = if (own) Color(0xFF263B27) else Surface, shape = RoundedCornerShape(14.dp), modifier = Modifier.padding(4.dp)) { Text(text, color = Color.White, modifier = Modifier.padding(12.dp)) } } }
@Composable private fun MHeard() { Column { Header("MHeard", "Ostatnie stacje radiowe"); LazyColumn { items(listOf("SR5DDD" to "2 min temu", "SP5KIL-9" to "8 min temu", "SQ5FBI-1" to "12 min temu")) { (call, age) -> ListRow(call, age) } } } }
@Composable private fun Monitor() { Column { Header("Monitor", "Ruch AX.25 i KISS"); LazyColumn { items(listOf("14:32:10  SR5DDD > SP5ME-1  I  69 bytes", "14:32:08  SP5ME-1 > SR5DDD  RR  0 bytes", "14:31:52  SR5DDD > ID  UI  115 bytes")) { ListRow(it, "") } } } }
@Composable private fun ListRow(title: String, subtitle: String) { Row(Modifier.fillMaxWidth().padding(16.dp), verticalAlignment = Alignment.CenterVertically) { Text("●", color = Lime, modifier = Modifier.padding(end = 14.dp)); Column { Text(title, color = Color.White); if (subtitle.isNotBlank()) Text(subtitle, color = Color.Gray) } } }
@Composable private fun Settings() { Column { Header("Ustawienia", "UPR Pocket 0.1.0 Alpha"); SettingSection("Stacja") { ListRow("Znak stacji", "SP5ME-1"); ListRow("Język", "Polski") }; SettingSection("Interfejsy TNC") { ListRow("KISS TCP/IP", "Nie skonfigurowano"); ListRow("Bluetooth Low Energy", "Wyszukaj urządzenie"); ListRow("Kanał KISS", "0") }; SettingSection("Aplikacja") { ListRow("Motyw", "Ciemny"); ListRow("Powiadomienia", "Włączone"); ListRow("Praca w tle", "Włączona") } } }
@Composable private fun SettingSection(title: String, content: @Composable ColumnScope.() -> Unit) { Text(title, color = Lime, fontWeight = FontWeight.Bold, modifier = Modifier.padding(start = 18.dp, top = 14.dp, bottom = 4.dp)); Column(Modifier.padding(horizontal = 10.dp), content = content) }
