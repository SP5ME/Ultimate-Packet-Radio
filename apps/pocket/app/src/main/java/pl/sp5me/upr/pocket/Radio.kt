package pl.sp5me.upr.pocket

import java.io.ByteArrayOutputStream
import java.net.*
import java.util.concurrent.ArrayBlockingQueue

internal fun valid(s: String) = Regex("[A-Z0-9]{1,6}(-([1-9]|1[0-5]))?").matches(s)

private fun address(call: String, flags: Int): ByteArray {
    require(valid(call))
    val ssid = call.substringAfter('-', "0").toInt()
    return call.substringBefore('-').padEnd(6).map { (it.code shl 1).toByte() }
        .toByteArray() + (flags or 96 or (ssid shl 1)).toByte()
}

internal fun kiss(bytes: ByteArray): ByteArray {
    val out = ByteArrayOutputStream()
    out.write(192)
    for (b in bytes) when (val n = b.toInt() and 255) {
        192, 219 -> { out.write(219); out.write(if (n == 192) 220 else 221) }
        else -> out.write(n)
    }
    out.write(192)
    return out.toByteArray()
}

internal class Decoder {
    private val buf = ByteArray(512)
    private var size = -1
    private var escape = false
    fun accept(n: Int, receive: (ByteArray) -> Unit) {
        if (n == 192) {
            if (size > 0 && !escape) receive(buf.copyOf(size))
            size = 0
            escape = false
        } else if (size in buf.indices) {
            if (escape) {
                escape = false
                if (n != 220 && n != 221) size = -1
                else buf[size++] = (if (n == 220) 192 else 219).toByte()
            } else if (n == 219) escape = true
            else buf[size++] = n.toByte()
        } else size = -1
    }
}

internal enum class Phase { OFF, TCP, READY, CALLING, CHAT, CLOSING }
internal data class Event(val phase: Phase? = null, val info: String = "",
    val monitor: String = "", val heard: String = "", val message: String = "",
    val own: Boolean = false, val ack: Boolean = false, val busy: Boolean? = null, val peer: String = "")

internal interface BlePort {
    fun open()
    fun read(buffer: ByteArray): Int
    fun write(data: ByteArray)
    fun close()
}

internal class Radio(val me: String, val channel: Int, val report: (Event) -> Unit) {
    @Volatile private var ble: BlePort? = null
    private val socket = Socket()
    private val actions = ArrayBlockingQueue<() -> Unit>(4)
    private val links = mutableMapOf<String, Link>()
    private fun now() = System.nanoTime() / 1000000
    fun call(target: String) = actions.offer {
        if (valid(target) && target != me && target !in links)
            Link(target).also { links[target] = it }.call()
    }
    fun disconnect(target: String) = actions.offer { links[target]?.disconnect() }
    fun send(target: String, text: String) = actions.offer { links[target]?.send(text) }

    fun close() { runCatching { socket.close() }; ble?.close() }

    fun start(host: String, port: Int, transport: BlePort? = null) {
        ble = transport
        kotlin.concurrent.thread { runTransport(host, port, transport) }
    }
    private fun runTransport(host: String, port: Int, transport: BlePort?) {
        var reason = "Rozłączono TNC"
        try {
            val stream = if (transport == null) {
                socket.connect(InetSocketAddress(host, port), 7000)
                socket.soTimeout = 200
                socket.getInputStream()
            } else {
                transport.open()
                null
            }
            val decoder = Decoder()
            val buf = ByteArray(2048)
            report(Event(Phase.READY, "TNC online · KISS $channel"))
            while (!socket.isClosed) {
                actions.poll()?.invoke()
                links.values.toList().forEach { it.tick() }
                val count = try { transport?.read(buf) ?: stream!!.read(buf) } catch (_: SocketTimeoutException) { continue }
                if (count < 0) break
                for (i in 0 until count) decoder.accept(buf[i].toInt() and 255, ::receive)
            }
        } catch (e: Exception) {
            if (!socket.isClosed) {
                val detail = e.message?.takeIf { it.isNotBlank() } ?: e.javaClass.simpleName
                reason = "Błąd TNC · $detail"
            }
        } finally {
            close()
            report(Event(Phase.OFF, reason))
        }
    }

    private fun receive(f: ByteArray) {
        fun u(i: Int) = f[i].toInt() and 255
        if (f.size < 16 || u(0) != channel * 16 || u(7) and 1 != 0) return
        fun name(i: Int): String {
            val base = (i until i + 6).map { (u(it) shr 1).toChar() }.joinToString("").trimEnd()
            val id = (u(i + 6) shr 1) and 15
            return if (id == 0) base else "$base-$id"
        }
        val from = name(8)
        val to = name(1)
        if (!valid(from) || !valid(to)) return
        var pos = 15
        while (u(pos - 1) and 1 == 0) {
            pos += 7
            if (pos >= f.size || pos > 71) return
        }
        val c = u(pos)
        val kind = c and 239
        val data = c and 1 == 0
        val text = if ((data || kind == 3) && f.size >= pos + 2 && u(pos+1) == 240)
            f.copyOfRange(pos+2, f.size).decodeToString().replace("\r\n","\n").replace('\r','\n').trimEnd('\n')
            else ""
        report(Event(monitor = "RX $from > $to · 0x" + c.toString(16) + " $text", heard = from))
        if (to == me && pos == 15) {
            val command = u(7) >= 128 && u(14) < 128
            val kind = c and 239
            if (kind == 47 && command) {
                // Accept an incoming SABM instead of silently dropping it.
                val link = links[from] ?: Link(from).also { links[from] = it }
                link.acceptIncoming()
            } else {
                links[from]?.handle(c, text, command, f.size - pos - 1)
            }
        }
    }

    private inner class Link(val peer: String) {
        private fun emit(event: Event) = report(event.copy(peer = peer))
        fun tick() {
            if (deadline != 0L && now() >= deadline) {
                if (++retries > 4) state(Phase.READY, "Brak odpowiedzi · sesja zakończona")
                else retry()
            }
        }
        private var phase = Phase.TCP
        private var tx = 0
        private var rx = 0
        private var pending = ""
        private var retries = 0
        private var deadline = 0L
        private var paused = false
        private fun state(next: Phase, label: String) {
            phase = next
            if (next == Phase.READY) links.remove(peer)
            retries = 0
            pending = ""
            paused = false
            deadline = 0
            emit(Event(next, label, busy = false))
        }
        fun call() {
            run {
                tx = 0
                rx = 0
                state(Phase.CALLING, "Wywołuję $peer")
                retry()
            }
        }
        fun acceptIncoming() {
            tx = 0
            rx = 0
            phase = Phase.CHAT
            retries = 0
            pending = ""
            paused = false
            deadline = 0
            write(0x73, response = true)
            emit(Event(Phase.CHAT, "Połączenie przychodzące · $peer", busy = false))
        }
        fun disconnect() {
            if (phase == Phase.CHAT || phase == Phase.CALLING) {
                state(Phase.CLOSING, "Rozłączam $peer")
                retry()
            }
        }
        fun send(text: String) {
            if (phase == Phase.CHAT && pending.isEmpty() && !paused && text.toByteArray().size <= 255 && text.isNotBlank()) {
                pending = text
                retries = 0
                retry()
                emit(Event(message = text, own = true, busy = true))
            }
        }
        private fun retry() {
            deadline = now() + 12000
            when (phase) {
                Phase.CALLING -> write(0x3f)
                Phase.CLOSING -> write(0x53)
                Phase.CHAT -> if (paused) write(17 + rx * 32)
                    else write(16 + tx * 2 + rx * 32, body = byteArrayOf(-16) + (pending + "\r").toByteArray())
                else -> Unit
            }
        }
        private fun write(c: Int, response: Boolean = false, body: ByteArray = byteArrayOf()) {
            val frame = byteArrayOf((channel shl 4).toByte()) +
                address(peer, if (response) 0 else 128) + address(me, if (response) 129 else 1) +
                c.toByte() + body
            ble?.write(kiss(frame)) ?: socket.getOutputStream().write(kiss(frame))
            emit(Event(monitor = "TX $me > $peer · 0x" + c.toString(16)))
        }

        fun handle(c: Int, text: String, command: Boolean, length: Int) {
            val kind = c and 239
            val data = c and 1 == 0
            val finalBit = c and 16
            when {
                kind == 15 || kind == 135 -> state(Phase.READY, "Sesja odrzucona lub przerwana")
                kind == 67 && command -> {
                    write(99 + finalBit, true)
                    state(Phase.READY, "Stacja zakończyła sesję")
                }
                kind == 99 && !command && finalBit != 0 -> when (phase) {
                    Phase.CALLING -> state(Phase.CHAT, "Połączono · $peer")
                    Phase.CLOSING -> state(Phase.READY, "Zakończono sesję")
                    else -> Unit
                }
                phase == Phase.CHAT && (data || c and 3 == 1) -> {
                    if (data && length < 1) return
                    val nr = c shr 5
                    if (pending.isNotEmpty() && nr == (tx + 1) % 8) {
                        tx = nr
                        pending = ""
                        deadline = 0
                        retries = 0
                        emit(Event(ack = true, busy = false))
                    }
                    if (!data) {
                        paused = c and 15 == 5
                        emit(Event(busy = paused || pending.isNotEmpty()))
                        if (paused) {
                            if (deadline == 0L) deadline = now() + 12000
                        } else if (pending.isEmpty()) deadline = 0
                    }
                    if (data && (c shr 1) and 7 == rx) {
                        rx = (rx + 1) % 8
                        if (text.isNotBlank()) emit(Event(message = text))
                    }
                    if (data || command && finalBit != 0)
                        write(1 + rx * 32 + (if (command) finalBit else 0), true)
                }
            }
        }
    }
}
