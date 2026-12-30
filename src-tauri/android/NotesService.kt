package tech.wameedh.app

import android.Manifest
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage

/**
 * P2.15 on Android: draws a note. Its words come ready from the server, in this phone's
 * language (server/src/push.rs, `shown`).
 */
class NotesService : FirebaseMessagingService() {
  companion object {
    private const val CHANNEL = "notes"
  }

  override fun onMessageReceived(message: RemoteMessage) {
    val n = message.data
    val note = n["note"] ?: return
    val title = n["title"] ?: return
    if (!NotesPlugin.on(this)) return
    // The bell of the app, when it is open.
    NotesPlugin.tell()
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
      ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
    ) {
      return
    }
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      getSystemService(NotificationManager::class.java).createNotificationChannel(
        NotificationChannel(CHANNEL, getString(R.string.app_name), NotificationManager.IMPORTANCE_HIGH)
      )
    }
    val body = n["body"].orEmpty()
    val drawn = NotificationCompat.Builder(this, CHANNEL)
      .setSmallIcon(R.drawable.ic_note)
      .setContentTitle(title)
      .setContentText(body)
      .setStyle(NotificationCompat.BigTextStyle().bigText(body))
      .setPriority(NotificationCompat.PRIORITY_HIGH)
      .setAutoCancel(true)
      .setContentIntent(opens(note, null, null))
    // A reminder is answered from its buttons (P2.11).
    val session = n["session"]
    if (session != null) {
      n["yes"]?.let { drawn.addAction(0, it, opens(note, session, "yes")) }
      n["no"]?.let { drawn.addAction(0, it, opens(note, session, "no")) }
    }
    // The same note sent twice shows once.
    NotificationManagerCompat.from(this).notify(note, 0, drawn.build())
  }

  private fun opens(note: String, session: String?, answer: String?): PendingIntent {
    val intent = Intent(this, MainActivity::class.java)
      // Different for each button: Android keeps one pending intent per action.
      .setAction("tech.wameedh.app.note/$note/${answer.orEmpty()}")
      .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
      .putExtra("note", note)
      .putExtra("session", session)
      .putExtra("answer", answer)
    return PendingIntent.getActivity(this, 0, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
  }
}
