package pl.sp5me.upr.pocket

import android.os.Bundle
import android.os.Handler
import android.os.Looper
import androidx.compose.foundation.verticalScroll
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
    var draft by mutableStateOf("")
    var busy by mutableStateOf(false)
    val chat = mutableStateListOf<Pair<String,Boolean>>()
    val monitor = mutableStateListOf<String>()
    val heard = mutableStateListOf<String>()
    fun connect() {
        prefs.edit().putString("me",me).putString("host",host).putString("port",port)
            .putString("channel",channel).apply()
        phase = Phase.TCP
        status = "Łączenie z TNC…"
        lateinit var client: Radio
        client = Radio(me,channel.toInt()) { event ->
            handler.post { if (radio === client) update(event) }
        }
        radio = client
        client.start(host,port.toInt())
    }
    private fun update(e: Event) {
        e.phase?.let { phase = it; status = e.info }
        e.busy?.let { busy = it }
        if (e.monitor.isNotEmpty()) {
            monitor.add(0,java.time.LocalTime.now().withNano(0).toString()+" "+e.monitor)
            if (monitor.size > 300) monitor.removeAt(300)
        }
        if (e.heard.isNotEmpty()) {
            heard.remove(e.heard)
            heard.add(0,e.heard)
            if (heard.size > 100) heard.removeAt(100)
        }
        if (e.message.isNotEmpty()) {
            chat.add(0,(e.message + if (e.own) " ✓" else "") to e.own)
            if (chat.size > 300) chat.removeAt(300)
        }
        if (e.ack) {
            val i = chat.indexOfFirst { it.second }
            if (i >= 0) chat[i] = (chat[i].first+"✓") to true
        }
    }
    override fun onCleared() { radio?.close() }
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
        Surface(color=Background) {
            Column(Modifier.fillMaxSize().safeDrawingPadding().imePadding()) {
                Header("UPR Pocket · "+tabs[tab],s.status)
                Column(Modifier.weight(1f).padding(horizontal=14.dp)) {
                    when(tab) {
                        3 -> Column(Modifier.verticalScroll(rememberScrollState())) {
                            Field("Twój znak z SSID",s.me,off) { s.me=it.trim().uppercase() }
                            Field("Adres TNC · KISS TCP",s.host,off) { s.host=it.trim() }
                            Field("Port TCP",s.port,off) { s.port=it }
                            Field("Kanał KISS (0–15)",s.channel,off) { s.channel=it }
                            if (off) Button(enabled=valid(s.me) && s.host.isNotBlank() &&
                                (s.port.toIntOrNull() ?: 0) in 1..65535 &&
                                (s.channel.toIntOrNull() ?: -1) in 0..15,
                                onClick={ s.connect() }) { Text("Połącz TNC") }
                            else Button(onClick={ s.radio?.close() }) { Text("Odłącz TNC") }
                            Text("Użyj unikalnego znaku i SSID. Dla SSID 0 wpisz sam znak.")
                        }
                        0 -> {
                            if (off) Button(onClick={ tab=3 }) { Text("Ustaw TNC") }
                            else if (ready) {
                                Field("Znak stacji docelowej",s.target,true) {
                                    s.target=it.trim().uppercase()
                                }
                                Button(enabled=valid(s.target) && s.target!=s.me,onClick={
                                    if (s.radio?.call(s.target)==true) {
                                        s.chat.clear()
                                        s.draft=""
                                        s.phase=Phase.CALLING
                                    }
                                }) { Text("Połącz AX.25") }
                            } else if (s.phase==Phase.CHAT || s.phase==Phase.CALLING)
                                TextButton(onClick={ s.radio?.disconnect() }) { Text("Zakończ sesję") }
                            LazyColumn(Modifier.weight(1f),reverseLayout=true) {
                                items(s.chat) { Bubble(it.first,it.second) }
                            }
                            if (s.phase==Phase.CHAT) {
                                Text("✓ zapis TCP   ✓✓ ACK AX.25",color=Lime,fontSize=12.sp)
                                Row(verticalAlignment=Alignment.CenterVertically) {
                                    OutlinedTextField(s.draft,{ s.draft=it },singleLine=true,
                                        modifier=Modifier.weight(1f),label={ Text("Tekst · "+s.draft.toByteArray().size+"/255") })
                                    TextButton(enabled=!s.busy && s.draft.isNotBlank() &&
                                        s.draft.toByteArray().size<=255,onClick={
                                        if (s.radio?.send(s.draft)==true) { s.busy=true; s.draft="" }
                                    }) { Text("Wyślij") }
                                }
                            }
                        }
                        else -> {
                            val rows = if(tab==1) s.heard else s.monitor
                            if(rows.isEmpty()) Text("Brak ramek na wybranym kanale")
                            LazyColumn {
                                items(rows) { line ->
                                    Text(line,Modifier.fillMaxWidth().clickable(enabled=tab==1 && ready) {
                                        s.target=line
                                        tab=0
                                    }.padding(vertical=10.dp))
                                }
                            }
                        }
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
@Composable private fun Header(title: String, subtitle: String? = null, back: (() -> Unit)? = null) {
    Row(Modifier.fillMaxWidth().padding(18.dp), verticalAlignment = Alignment.CenterVertically) {
        if (back != null) Text("‹", color = Lime, fontSize = 34.sp, modifier = Modifier.clickable { back() }.padding(end = 12.dp))
        if (back == null) androidx.compose.foundation.Image(painterResource(R.drawable.upr_pocket_icon), "UPR", Modifier.size(42.dp).padding(end = 10.dp))
        Column { Text(title, color = Color.White, fontSize = 23.sp, fontWeight = FontWeight.Bold); subtitle?.let { Text(it, color = Lime, fontSize = 13.sp) } }
    }
}

@Composable private fun Bubble(text: String, own: Boolean) { Row(Modifier.fillMaxWidth(), horizontalArrangement = if (own) Arrangement.End else Arrangement.Start) { Surface(color = if (own) Color(0xFF263B27) else Surface, shape = RoundedCornerShape(14.dp), modifier = Modifier.padding(4.dp)) { Text(text, color = Color.White, modifier = Modifier.padding(12.dp)) } } }
