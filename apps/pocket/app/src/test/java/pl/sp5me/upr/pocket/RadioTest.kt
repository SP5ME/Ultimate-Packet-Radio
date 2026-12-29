package pl.sp5me.upr.pocket

import org.junit.Test
import java.net.ServerSocket
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit

class RadioTest {
    @Test fun conversation() {
        val events = LinkedBlockingQueue<Event>()
        val radio = Radio("A1", 0) { events.add(it) }
        fun awaitEvent(matches: (Event) -> Boolean) {
            while (!matches(events.poll(4,TimeUnit.SECONDS) ?: error("timeout"))) {}
        }
        ServerSocket(0,1,java.net.InetAddress.getByName("127.0.0.1")).use { server ->
            server.soTimeout = 4000
            radio.start("127.0.0.1",server.localPort)
            server.accept().use { socket ->
                socket.soTimeout = 4000
                fun read(): ByteArray {
                    val decoder = Decoder()
                    var result: ByteArray? = null
                    while (result == null) {
                        val b = socket.getInputStream().read()
                        check(b >= 0)
                        decoder.accept(b) { result = it }
                    }
                    return result!!
                }
                fun reply(control: Int, text: String = "", second: Boolean = false) {
                    val body = if (text.isEmpty()) byteArrayOf() else byteArrayOf(-16)+text.toByteArray()
                    socket.getOutputStream().write(kiss(byteArrayOf(0,-126,98,64,64,64,64,96,
                        (if(second) -122 else -124).toByte(),100,64,64,64,64,-31,control.toByte())+body))
                }
                awaitEvent { it.phase == Phase.READY }
                radio.call("B2")
                check(read()[15].toInt()==63)
                reply(115)
                awaitEvent { it.phase == Phase.CHAT }
                radio.call("C2")
                check(read()[1].toInt()==-122)
                reply(115,second=true)
                awaitEvent { it.phase==Phase.CHAT && it.peer=="C2" }
                radio.send("B2","MH 1")
                check(read().drop(15).toByteArray().contentEquals(byteArrayOf(16,-16)+"MH 1\r".toByteArray()))
                reply(48,"hello\r")
                awaitEvent { it.ack }
                awaitEvent { it.message=="hello" }
                check(read()[15].toInt()==33)
                reply(48,"hello\r")
                check(read()[15].toInt()==33)
                check(events.none { it.message=="hello" })
                radio.disconnect("B2")
                check(read()[15].toInt()==83)
                reply(115)
                awaitEvent { it.phase == Phase.READY && it.peer=="B2" }
                radio.send("C2","TEST")
                val packet = read()
                check(packet[1].toInt()==-122 && packet[15].toInt()==16)
                reply(48,"ok",true)
                awaitEvent { it.ack && it.peer=="C2" }
                awaitEvent { it.message=="ok" && it.peer=="C2" }
            }
        }
    }
}
