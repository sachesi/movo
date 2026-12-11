package org.movo.app

import android.app.Application
import android.app.UiModeManager
import android.content.Context
import android.content.pm.ApplicationInfo
import android.content.res.Configuration
import android.os.StrictMode
import coil3.ImageLoader
import coil3.PlatformContext
import coil3.SingletonImageLoader
import coil3.disk.DiskCache
import coil3.disk.directory
import coil3.memory.MemoryCache
import coil3.network.okhttp.OkHttpNetworkFetcherFactory
import coil3.request.allowRgb565
import coil3.request.crossfade
import coil3.size.Precision
import kotlinx.coroutines.Dispatchers
import okhttp3.ConnectionPool
import okhttp3.Dispatcher
import okhttp3.OkHttpClient
import java.util.concurrent.TimeUnit

private const val IMAGE_USER_AGENT =
    "Mozilla/5.0 (Linux; Android 15; Mobile) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36"
private const val IMAGE_REFERER = "https://hdrzk.org"
private const val DISK_CACHE_BYTES = 128L * 1024L * 1024L

/**
 * Configures the shared Coil image loader with provider headers, bounded memory/disk caches
 * (tighter on memory-constrained TV boxes), capped decode parallelism so image decodes do not
 * starve the Compose main thread on quad-core TVs, and RGB_565 decoding on TV.
 */
class MovoApplication : Application(), SingletonImageLoader.Factory {
    override fun onCreate() {
        super.onCreate()
        if (applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0) {
            StrictMode.setThreadPolicy(StrictMode.ThreadPolicy.Builder().detectAll().penaltyLog().build())
            StrictMode.setVmPolicy(StrictMode.VmPolicy.Builder().detectAll().penaltyLog().build())
        }
    }

    override fun newImageLoader(context: PlatformContext): ImageLoader {
        val tv = isTelevision()
        return ImageLoader.Builder(context)
            .crossfade(!tv)
            .allowRgb565(tv)
            .precision(Precision.INEXACT)
            .decoderCoroutineContext(Dispatchers.IO.limitedParallelism(if (tv) 2 else 4))
            .fetcherCoroutineContext(Dispatchers.IO.limitedParallelism(if (tv) 4 else 8))
            .components {
                add(
                    OkHttpNetworkFetcherFactory(
                        callFactory = {
                            OkHttpClient.Builder()
                                .dispatcher(
                                    Dispatcher().apply {
                                        maxRequests = if (tv) 12 else 32
                                        maxRequestsPerHost = if (tv) 4 else 8
                                    },
                                )
                                .connectionPool(ConnectionPool(if (tv) 4 else 8, 5, TimeUnit.MINUTES))
                                .connectTimeout(15, TimeUnit.SECONDS)
                                .readTimeout(20, TimeUnit.SECONDS)
                                .addInterceptor { chain ->
                                    val original = chain.request()
                                    val req = original.newBuilder()
                                        .header("User-Agent", IMAGE_USER_AGENT)
                                        .header("Referer", IMAGE_REFERER)
                                        .build()
                                    chain.proceed(req)
                                }
                                .build()
                        },
                    ),
                )
            }
            .memoryCache {
                MemoryCache.Builder()
                    .maxSizePercent(this, if (tv) 0.15 else 0.25)
                    .build()
            }
            .diskCache {
                DiskCache.Builder()
                    .directory(cacheDir.resolve("posters"))
                    .maxSizeBytes(DISK_CACHE_BYTES)
                    .build()
            }
            .build()
    }

    private fun isTelevision() =
        (getSystemService(Context.UI_MODE_SERVICE) as UiModeManager).currentModeType ==
            Configuration.UI_MODE_TYPE_TELEVISION
}
