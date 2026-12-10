package org.movo.app.core

/**
 * Bounded LRU cache of fetched [MediaDetails] so navigating Back along a chain of related titles
 * or returning from a genre/collection listing restores the title immediately instead of
 * re-fetching it over the network.
 */
internal class DetailsCache(private val capacity: Int = 8) {
    private val entries = object : LinkedHashMap<String, MediaDetails>(capacity + 1, 0.75f, true) {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<String, MediaDetails>): Boolean =
            size > capacity
    }

    operator fun get(url: String): MediaDetails? = entries[url]

    operator fun set(url: String, details: MediaDetails) {
        entries[url] = details
    }

    fun remove(url: String) {
        entries.remove(url)
    }

    fun clear() {
        entries.clear()
    }
}
