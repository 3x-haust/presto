package dev.presto.autofill

import dev.presto.ffi.Session

object SessionHolder {
    var graceMillis: Long = 5 * 60_000L
    private var session: Session? = null
    private var lastUse = 0L

    @Synchronized
    fun current(now: Long = System.currentTimeMillis()): Session? {
        val s = session ?: return null
        if (now - lastUse > graceMillis || s.isLocked()) {
            lock()
            return null
        }
        lastUse = now
        return s
    }

    @Synchronized
    fun keep(s: Session, now: Long = System.currentTimeMillis()) {
        if (session !== s) session?.lock()
        session = s
        lastUse = now
    }

    @Synchronized
    fun lock() {
        session?.lock()
        session = null
    }
}
