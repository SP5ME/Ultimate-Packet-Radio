package pl.sp5me.upr.pocket

import android.os.Bundle
import kotlinx.coroutines.launch
import android.os.Handler
import android.os.Looper
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.rememberScrollState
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
    override fun onCreate(savedInstanceState: Bundle?) { super.onCreate(savedInstanceState); val model = androidx.lifecycle.ViewModelProvider(this, object: androidx.lifecycle.ViewModelProvider.Factory {
        override fun <T: androidx.lifecycle.ViewModel> create(modelClass: Class<T>): T =
            modelClass.cast(Pocket(getSharedPreferences("tnc", MODE_PRIVATE)))!!
    })[Pocket::class.java]
    setContent { PocketApp(model) } }
}


private class Conversation {
    var phase by mutableStateOf(Phase.CALLING)
    var status by mutableStateOf("Łączenie…")
    var unread by mutableStateOf(false)
    var draft by mutableStateOf("")
    var busy by mutableStateOf(false)
    val chat = mutableStateListOf<Pair<String,Boolean>>()

    fun update(e: Event) {
        e.phase?.let { phase = it; status = e.info }
        e.busy?.let { busy = it }
        if (e.message.isNotEmpty()) {
            chat.add(0,(e.message + if (e.own) " ✓" else "") to e.own)
            if (chat.size > 300) chat.removeAt(300)
        }
        if (e.ack) {
            val i = chat.indexOfFirst { it.second }
            if (i >= 0) chat[i] = (chat[i].first+"✓") to true
        }
    }
}

private class Pocket(val prefs: android.content.SharedPreferences) : androidx.lifecycle.ViewModel() {
    private val handler = Handler(Looper.getMainLooper())
    var radio: Radio? = null
    var phase by mutableStateOf(Phase.OFF)
    var status by mutableStateOf("Skonfiguruj TNC")
    var me by mutableStateOf(prefs.getString("me","")!!)
    var host by mutableStateOf(prefs.getString("host","")!!)
    var port by mutableStateOf(prefs.getString("port","8001")!!)
    var channel by mutableStateOf(prefs.getString("channel","0")!!)
    var target by mutableStateOf("")
    val sessions = mutableStateMapOf<String, Conversation>()
    var selected by mutableStateOf("")
    val monitor = mutableStateListOf<String>()
    val heard = mutableStateListOf<String>()
    var ble by mutableStateOf(prefs.getBoolean("ble", false))
    var bleAddress by mutableStateOf(prefs.getString("bleAddress", "")!!)
    private var reconnectEnabled = false
    private var reconnectScheduled = false
    fun saveSettings() {
        prefs.edit().putBoolean("ble", ble).putString("bleAddress", bleAddress).putString("me", me).putString("host", host)
            .putString("port", port).putString("channel", channel).apply()
    }
    fun connect(transport: BlePort? = null) {
        reconnectEnabled = true
        reconnectScheduled = false
        saveSettings()
        phase = Phase.TCP
        status = "Łączenie z TNC…"
        lateinit var client: Radio
        client = Radio(me,channel.toInt()) { event ->
            handler.post { if (radio === client) update(event) }
        }
        radio = client
        client.start(host,port.toIntOrNull() ?: 0, transport)
    }
    fun disconnect() {
        reconnectEnabled = false
        reconnectScheduled = false
        radio?.close()
        radio = null
    }
    fun removeSession(peer: String) {
        sessions.remove(peer)
        if (selected == peer) {
            selected = sessions.keys.firstOrNull().orEmpty()
            target = selected
        }
    }
    private fun update(e: Event) {
        if (e.peer.isEmpty()) {
            e.phase?.let { phase = it; status = e.info }
            if (phase == Phase.OFF) {
                sessions.values.forEach { it.update(Event(Phase.READY,"TNC offline")) }
                if (reconnectEnabled && !ble && host.isNotBlank() && !reconnectScheduled) {
                    reconnectScheduled = true
                    status = "TNC offline · ponawiam za 5 s"
                    handler.postDelayed({
                        reconnectScheduled = false
                        if (reconnectEnabled && phase == Phase.OFF) connect()
                    }, 5000)
                }
            }
        } else {
            // A remote SABM can arrive without a locally-created conversation.
            // Create it before applying the CHAT event emitted by Radio.
            val session = sessions.getOrPut(e.peer) { Conversation().also { it.phase = e.phase ?: Phase.CHAT } }
            session.update(e)
            if (e.message.isNotEmpty() && !e.own && selected != e.peer) session.unread = true
            if (selected.isEmpty() && e.phase == Phase.CHAT) selected = e.peer
        }
        if (e.monitor.isNotEmpty()) {
            monitor.add(0,java.time.LocalTime.now().withNano(0).toString()+" "+e.monitor)
            if (monitor.size > 300) monitor.removeAt(300)
        }
        if (e.heard.isNotEmpty()) {
            heard.remove(e.heard)
            heard.add(0,e.heard)
            if (heard.size > 100) heard.removeAt(100)
        }
    }
    override fun onCleared() { reconnectEnabled = false; handler.removeCallbacksAndMessages(null); radio?.close() }
}

@Composable private fun Field(label: String, value: String, active: Boolean, change: (String)->Unit) {
    OutlinedTextField(value, change, singleLine=true, enabled=active, label={ Text(label) },
        modifier=Modifier.fillMaxWidth().padding(vertical=4.dp))
}

@Composable private fun PocketApp(s: Pocket) {
    var tab by androidx.compose.runtime.saveable.rememberSaveable { mutableStateOf(3) }
    val tabs = listOf("Rozmowy","MHeard","Monitor","Ustawienia")
    val off = s.phase == Phase.OFF
    val ready = s.phase == Phase.READY
    MaterialTheme(colorScheme=darkColorScheme(primary=Lime, background=Background,surface=Surface)) {
        val drawer = rememberDrawerState(DrawerValue.Closed)
        val scope = rememberCoroutineScope()
        val current = s.sessions[s.selected]
        var confirmDisconnect by remember { mutableStateOf(false) }
        androidx.activity.compose.BackHandler(drawer.isOpen) { scope.launch { drawer.close() } }
        ModalNavigationDrawer(drawerState=drawer, drawerContent={
            ModalDrawerSheet {
                Column(Modifier.verticalScroll(rememberScrollState()).padding(16.dp)) {
                    Text("Sesje AX.25",style=MaterialTheme.typography.titleLarge)
                    TextButton(onClick={
                        s.selected=""
                        s.target=""
                        tab=0
                        scope.launch { drawer.close() }
                    }) { Text("＋ Nowa sesja") }
                    s.sessions.forEach { (call, session) ->
                        NavigationDrawerItem(selected=s.selected==call, label={
                            Text((if(session.unread) "● " else "")+call+"\n"+session.status)
                        }, onClick={
                            s.target=call
                            s.selected=call
                            session.unread=false
                            tab=0
                            scope.launch { drawer.close() }
                        })
                    }
                }
            }
        }) {
        Surface(color=Background) {
            // Apply system safe-area padding once. IME padding here used to lift the
            // whole layout (including NavigationBar), leaving a large empty strip
            // above the keyboard. The chat input follows the resized content area.
            Column(Modifier.fillMaxSize().safeDrawingPadding()) {
                Row(verticalAlignment=Alignment.CenterVertically) {
                    TextButton(onClick={ scope.launch { drawer.open() } }) {
                        Text(if(s.sessions.values.any { it.unread }) "☰ Sesje ●" else "☰ Sesje")
                    }
                    Header(if(tab==0 && current!=null) s.selected else tabs[tab],
                        if(tab==0 && current!=null) current.status else s.status)
                }
                Column(Modifier.weight(1f).padding(horizontal=14.dp)) {
                    when(tab) {
                        3 -> Column(Modifier.verticalScroll(rememberScrollState())) {
                            Field("Twój znak z SSID",s.me,off) { s.me=it.trim().uppercase(); s.saveSettings() }
                            Row {
                                TextButton(enabled=off,onClick={s.ble=false; s.saveSettings()}) { Text(if(!s.ble) "● TCP/IP" else "TCP/IP") }
                                TextButton(enabled=off,onClick={s.ble=true; s.saveSettings()}) { Text(if(s.ble) "● BLE Ferrite" else "BLE Ferrite") }
                            }
                            if (!s.ble) Field("Adres TNC · KISS TCP",s.host,off) { s.host=it.trim(); s.saveSettings() }
                            if (!s.ble) Field("Port TCP",s.port,off) { s.port=it; s.saveSettings() }
                            Field("Kanał KISS (0–15)",s.channel,off) { s.channel=it; s.saveSettings() }
                            if (off && s.ble) {
                                val ok = valid(s.me) && (s.channel.toIntOrNull() ?: -1) in 0..15
                                if (!ok) Text("Podaj znak i kanał KISS")
                                FerritePicker(ok, s.bleAddress) { transport, address ->
                                    s.bleAddress = address
                                    s.saveSettings()
                                    s.connect(transport)
                                }
                            } else if (off) Button(enabled=valid(s.me) && s.host.isNotBlank() &&
                                (s.port.toIntOrNull() ?: 0) in 1..65535 &&
                                (s.channel.toIntOrNull() ?: -1) in 0..15,
                                onClick={ s.connect() }) { Text("Połącz TNC") }
                            else Button(onClick={ s.disconnect() }) { Text("Odłącz TNC") }
                            Text("Użyj unikalnego znaku i SSID. Dla SSID 0 wpisz sam znak.")
                        }
                        0 -> {
                            if (s.sessions.isNotEmpty()) {
                                Row(
                                    Modifier.fillMaxWidth().horizontalScroll(rememberScrollState())
                                        .padding(bottom = 6.dp),
                                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                                ) {
                                    s.sessions.forEach { (call, session) ->
                                        FilterChip(
                                            selected = s.selected == call,
                                            onClick = {
                                                s.selected = call
                                                s.target = call
                                                session.unread = false
                                            },
                                            label = { Text(if (session.unread) "● $call" else call) }
                                        )
                                    }
                                }
                            }
                            if (off) {
                                val canReconnect = !s.ble && valid(s.me) && s.host.isNotBlank() &&
                                    (s.port.toIntOrNull() ?: 0) in 1..65535 &&
                                    (s.channel.toIntOrNull() ?: -1) in 0..15
                                if (canReconnect) {
                                    Button(onClick={ s.connect() }) { Text("Połącz ponownie z TNC") }
                                }
                                Button(onClick={ tab=3 }) { Text("Ustaw TNC") }
                            }
                            else if (ready && (current==null || current.phase==Phase.READY)) {
                                if (current != null) {
                                    TextButton(onClick={ s.removeSession(s.selected) }) { Text("Usuń zakończoną sesję") }
                                }
                                Field("Znak stacji docelowej",s.target,true) {
                                    s.target=it.trim().uppercase()
                                }
                                Button(enabled=valid(s.target) && s.target!=s.me && (s.sessions[s.target]?.phase ?: Phase.READY)==Phase.READY,onClick={
                                    if (s.radio?.call(s.target)==true) {
                                        s.selected=s.target
                                        s.sessions[s.target]=Conversation()
                                    }
                                }) { Text("Połącz AX.25") }
                            } else if (current?.phase==Phase.CHAT || current?.phase==Phase.CALLING)
                                TextButton(onClick={ confirmDisconnect = true }) { Text("Zakończ sesję") }
                            if (current!=null) {
                            LazyColumn(Modifier.weight(1f),reverseLayout=true) {
                                items(current.chat) { Bubble(it.first,it.second) }
                            }
                            if (current.phase==Phase.CHAT) {
                                Text("✓ zapis KISS   ✓✓ ACK AX.25",color=Lime,fontSize=12.sp)
                                Row(verticalAlignment=Alignment.CenterVertically) {
                                    OutlinedTextField(current.draft,{ current.draft=it },singleLine=true,
                                        modifier=Modifier.weight(1f),label={ Text("Tekst · "+current.draft.toByteArray().size+"/255") })
                                    TextButton(enabled=!current.busy && current.draft.isNotBlank() &&
                                        current.draft.toByteArray().size<=255,onClick={
                                        if (s.radio?.send(s.selected,current.draft)==true) { current.busy=true; current.draft="" }
                                    }) { Text("Wyślij") }
                                }
                            }
                        }
                        }
                        else -> {
                            val rows = if(tab==1) s.heard else s.monitor
                            if(rows.isEmpty()) Text("Brak ramek na wybranym kanale")
                            LazyColumn {
                                items(rows) { line ->
                                    Text(line,Modifier.fillMaxWidth().clickable(enabled=tab==1 && ready) {
                                        s.selected=""
                                        s.target=line
                                        tab=0
                                    }.padding(vertical=10.dp))
                                }
                            }
                        }
                    }
                    if (confirmDisconnect) {
                        AlertDialog(
                            onDismissRequest = { confirmDisconnect = false },
                            title = { Text("Zakończyć sesję?") },
                            text = { Text("Aktywna sesja AX.25 zostanie rozłączona.") },
                            confirmButton = {
                                TextButton(onClick = {
                                    confirmDisconnect = false
                                    s.radio?.disconnect(s.selected)
                                }) { Text("Rozłącz") }
                            },
                            dismissButton = {
                                TextButton(onClick = { confirmDisconnect = false }) { Text("Anuluj") }
                            }
                        )
                    }
                }
                NavigationBar(containerColor=Surface, windowInsets=WindowInsets(0,0,0,0)) {
                    tabs.forEachIndexed { i,t ->
                        NavigationBarItem(selected=tab==i,onClick={tab=i},
                            icon={Text(listOf("✉","◉","≡","⚙")[i])},label={Text(t)})
                    }
                }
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

@Composable private fun Bubble(text: String, own: Boolean) { Row(Modifier.fillMaxWidth(), horizontalArrangement = if (own) Arrangement.End else Arrangement.Start) { Surface(color = if (own) Color(0xFF263B27) else Surface, shape = RoundedCornerShape(14.dp), modifier = Modifier.padding(4.dp)) { Text(text, color = Color.White, modifier = Modifier.padding(12.dp)) } } }
