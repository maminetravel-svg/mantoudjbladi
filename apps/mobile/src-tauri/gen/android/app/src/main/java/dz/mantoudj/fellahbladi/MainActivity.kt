package dz.mantoudj.fellahbladi

import android.app.NotificationChannel
import android.app.NotificationManager
import android.os.Build
import android.os.Bundle
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    createNotificationChannels()
  }

  // Push channels the server targets (plan 13.2); users can tune each in system settings.
  private fun createNotificationChannels() {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    val nm = getSystemService(NotificationManager::class.java)
    nm.createNotificationChannels(
      listOf(
        NotificationChannel("requests", getString(R.string.channel_requests), NotificationManager.IMPORTANCE_HIGH),
        NotificationChannel("moderation", getString(R.string.channel_moderation), NotificationManager.IMPORTANCE_DEFAULT),
        NotificationChannel("general", getString(R.string.channel_general), NotificationManager.IMPORTANCE_DEFAULT),
      ),
    )
  }
}
