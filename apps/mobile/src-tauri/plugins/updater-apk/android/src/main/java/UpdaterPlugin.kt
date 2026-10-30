package dz.mantoudj.updater

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.content.FileProvider
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Channel
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import kotlin.concurrent.thread

@InvokeArg
class InstallArgs {
  lateinit var url: String
  lateinit var sha256: String
  var onProgress: Channel? = null
}

@TauriPlugin
class UpdaterPlugin(private val activity: Activity) : Plugin(activity) {
  @Command
  fun download_and_install(invoke: Invoke) {
    val args = invoke.parseArgs(InstallArgs::class.java)

    // Android 8+: the user must allow this app to install packages once.
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O &&
      !activity.packageManager.canRequestPackageInstalls()
    ) {
      activity.startActivity(
        Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${activity.packageName}")),
      )
      invoke.reject("permission: allow installs from this app, then retry")
      return
    }

    thread {
      try {
        val dir = File(activity.cacheDir, "updates").apply { mkdirs() }
        dir.listFiles()?.forEach { it.delete() }
        val file = File(dir, "update.apk")
        val digest = MessageDigest.getInstance("SHA-256")

        val conn = URL(args.url).openConnection() as HttpURLConnection
        conn.connectTimeout = 15_000
        conn.readTimeout = 30_000
        conn.instanceFollowRedirects = true
        if (conn.responseCode !in 200..299) throw Exception("http ${conn.responseCode}")
        val total = conn.contentLengthLong
        var done = 0L
        var lastSent = -1
        conn.inputStream.use { input ->
          file.outputStream().use { out ->
            val buf = ByteArray(64 * 1024)
            while (true) {
              val n = input.read(buf)
              if (n < 0) break
              out.write(buf, 0, n)
              digest.update(buf, 0, n)
              done += n
              if (total > 0) {
                val pct = (done * 100 / total).toInt()
                if (pct != lastSent) {
                  lastSent = pct
                  args.onProgress?.sendObject(done.toDouble() / total)
                }
              }
            }
          }
        }

        val actual = digest.digest().joinToString("") { "%02x".format(it) }
        if (!actual.equals(args.sha256, ignoreCase = true)) {
          file.delete()
          invoke.reject("sha256 mismatch")
          return@thread
        }

        val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.fileprovider", file)
        val intent = Intent(Intent.ACTION_VIEW).apply {
          setDataAndType(uri, "application/vnd.android.package-archive")
          addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        activity.runOnUiThread { activity.startActivity(intent) }
        invoke.resolve()
      } catch (e: Exception) {
        invoke.reject(e.message ?: "download failed")
      }
    }
  }
}
