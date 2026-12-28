// Menggantikan MainActivity bawaan Dioxus: jembatan notifikasi dan pemeriksaan di latar belakang.
package dev.dioxus.main

import android.app.Activity
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import android.net.Uri
import android.os.Build
import android.webkit.JavascriptInterface
import android.webkit.WebView
import java.net.HttpURLConnection
import java.net.URL
import kotlin.concurrent.thread
import org.json.JSONArray
import org.json.JSONObject

typealias BuildConfig = id.aninusa.app.BuildConfig

private const val PREFS = "aninusa"
private const val CHANNEL = "episode"
private const val PERIODIC = 1
private const val TEST = 2

class MainActivity : WryActivity() {
    // Dipanggil sebelum halaman dimuat, jadi window.AniNative langsung tersedia.
    override fun onWebViewCreate(webView: WebView) {
        webView.addJavascriptInterface(Bridge(this), "AniNative")
    }
}

class Bridge(private val activity: Activity) {
    private val jobs get() = activity.getSystemService(Context.JOB_SCHEDULER_SERVICE) as JobScheduler

    @JavascriptInterface
    fun enable() {
        if (Build.VERSION.SDK_INT >= 33) {
            activity.runOnUiThread {
                activity.requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"), 1)
            }
        }
        val service = ComponentName(activity, CheckService::class.java)
        jobs.schedule(JobInfo.Builder(PERIODIC, service)
            .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
            .setPeriodic(60 * 60 * 1000L)
            .setPersisted(true)
            .build())
        // Notifikasi uji: membuktikan kerja latar belakang walau aplikasi sudah ditutup.
        jobs.schedule(JobInfo.Builder(TEST, service)
            .setMinimumLatency(15_000L)
            .setOverrideDeadline(30_000L)
            .build())
    }

    @JavascriptInterface
    fun disable() = jobs.cancelAll()

    @JavascriptInterface
    fun state(): String {
        val manager = activity.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        return when {
            jobs.getPendingJob(PERIODIC) == null -> "off"
            !manager.areNotificationsEnabled() -> "blocked"
            else -> "on"
        }
    }

    @JavascriptInterface
    fun watch(api: String, titles: String) {
        activity.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .edit().putString("api", api).putString("titles", titles).apply()
    }
}

class CheckService : JobService() {
    override fun onStartJob(params: JobParameters): Boolean {
        if (params.jobId == TEST) {
            show(0, "Notifikasi AniNusa aktif", "Episode baru akan muncul di sini.")
            return false
        }
        thread {
            check()
            jobFinished(params, false)
        }
        return true
    }

    override fun onStopJob(params: JobParameters) = true

    private fun check() {
        val prefs = getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val api = prefs.getString("api", null) ?: return
        // Aturan jaringan Android menolak HTTP biasa.
        if (!api.startsWith("https://")) return
        val titles = JSONArray(prefs.getString("titles", null) ?: "[]")
        for (i in 0 until titles.length()) {
            try {
                val title = titles.getJSONObject(i)
                val id = title.getString("id")
                val http = URL("$api/catalog/${Uri.encode(id)}").openConnection() as HttpURLConnection
                http.connectTimeout = 10_000
                http.readTimeout = 10_000
                val body = http.inputStream.bufferedReader().use { it.readText() }
                val count = JSONObject(body).getJSONArray("episodes").length()
                // Pemeriksaan pertama hanya mencatat jumlahnya.
                val old = prefs.getInt("count:$id", count)
                if (count > old) show(id.hashCode(), title.getString("title"), "${count - old} episode/bab baru")
                prefs.edit().putInt("count:$id", count).apply()
            } catch (e: Exception) {
                // Judul ini dicoba lagi pada pemeriksaan berikutnya.
            }
        }
    }

    private fun show(id: Int, title: String, text: String) {
        val manager = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        val builder = if (Build.VERSION.SDK_INT >= 26) {
            manager.createNotificationChannel(
                NotificationChannel(CHANNEL, "Episode baru", NotificationManager.IMPORTANCE_DEFAULT))
            Notification.Builder(this, CHANNEL)
        } else {
            @Suppress("DEPRECATION") Notification.Builder(this)
        }
        // Sama seperti mengetuk ikon aplikasi, agar tidak membuat Activity kedua.
        val open = PendingIntent.getActivity(this, 0,
            packageManager.getLaunchIntentForPackage(packageName)!!, PendingIntent.FLAG_IMMUTABLE)
        manager.notify(id, builder.setSmallIcon(android.R.drawable.ic_dialog_info)
            .setContentTitle(title).setContentText(text)
            .setContentIntent(open).setAutoCancel(true).build())
    }
}
