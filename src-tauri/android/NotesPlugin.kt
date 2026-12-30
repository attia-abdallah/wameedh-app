package tech.wameedh.app

import android.app.Activity
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.webkit.WebView
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import com.google.firebase.messaging.FirebaseMessaging

/**
 * P2.15 on Android: this phone's address at Firebase, and the notification that was pressed.
 * NotesService shows them. The page (crates/ui/src/shared/push.rs) asks; it hears the event
 * "wameedh-note" when something came or was pressed while the app is open.
 */
@TauriPlugin
class NotesPlugin(private val activity: Activity) : Plugin(activity) {
  companion object {
    private const val KEPT = "notes"
    private const val ON = "on"
    private var page: WebView? = null

    /** Someone is signed in on this phone. Nothing is shown otherwise. */
    fun on(context: Context): Boolean =
      context.getSharedPreferences(KEPT, Context.MODE_PRIVATE).getBoolean(ON, false)

    private fun keep(context: Context, on: Boolean) {
      context.getSharedPreferences(KEPT, Context.MODE_PRIVATE).edit().putBoolean(ON, on).apply()
    }

    /** Tells the open page, which reads the rest itself. */
    fun tell() {
      page?.let { p ->
        p.post { p.evaluateJavascript("window.dispatchEvent(new Event('wameedh-note'))", null) }
      }
    }
  }

  private var pressed: JSObject? = null

  override fun load(webView: WebView) {
    page = webView
    // Pressed while the app was closed.
    hold(activity.intent)
  }

  override fun onNewIntent(intent: Intent) {
    if (hold(intent)) tell()
  }

  override fun onDestroy() {
    page = null
  }

  private fun hold(intent: Intent?): Boolean {
    val note = intent?.getStringExtra("note") ?: return false
    pressed = JSObject().apply {
      put("note", note)
      put("session", intent.getStringExtra("session"))
      put("answer", intent.getStringExtra("answer"))
    }
    // Android gives the same intent again when it reopens the app: it was answered once.
    intent.removeExtra("note")
    return true
  }

  /** What was pressed, once. */
  @Command
  fun pressed(invoke: Invoke) {
    val was = pressed ?: JSObject()
    pressed = null
    invoke.resolve(was)
  }

  /** Where to reach this phone; empty when this build has no Firebase, or Google can't be reached. */
  @Command
  fun address(invoke: Invoke) {
    val firebase = try {
      FirebaseMessaging.getInstance()
    } catch (e: IllegalStateException) {
      invoke.resolve(JSObject())
      return
    }
    firebase.token.addOnCompleteListener { got ->
      val answer = JSObject()
      if (got.isSuccessful) {
        keep(activity, true)
        answer.put("address", got.result)
      }
      invoke.resolve(answer)
    }
  }

  /** Nobody is signed in here any more: stops at once, also without a connection. */
  @Command
  fun leave(invoke: Invoke) {
    if (!on(activity)) {
      invoke.resolve()
      return
    }
    keep(activity, false)
    activity.getSystemService(NotificationManager::class.java).cancelAll()
    try {
      FirebaseMessaging.getInstance().deleteToken()
    } catch (e: IllegalStateException) {
      // No Firebase in this build.
    }
    invoke.resolve()
  }
}
