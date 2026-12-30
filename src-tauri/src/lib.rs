//! The native shell. The whole interface is the Leptos app in `crates/ui`; this side
//! only adds what a web page can't do: the system window frame (design-rules 18.2),
//! notifications and the QR scanner on phones. Deep links and self-updates on
//! Windows and Linux are added when their keys and link domain exist.

/// P0.21 "Close the app" after the account is deleted: ends the app on every platform.
#[tauri::command]
fn quit(app: tauri::AppHandle) {
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init());

    #[cfg(mobile)]
    let builder = builder.plugin(tauri_plugin_barcode_scanner::init());

    // P2.15: src-tauri/android, put into the project by tools/android-notes.py.
    #[cfg(target_os = "android")]
    let builder = builder.plugin(
        tauri::plugin::Builder::<tauri::Wry>::new("notes")
            .setup(|_, api| {
                api.register_android_plugin("tech.wameedh.app", "NotesPlugin")?;
                Ok(())
            })
            .build(),
    );

    // tools/run-desktop.ps1 (the desktop icon) sets WAMEEDH_FRESH: each opening
    // forgets the language, theme, terms and sign-in, as on a first install. The
    // script runs before the page's own code, once per opening (reloads keep state).
    #[cfg(debug_assertions)]
    let builder = if std::env::var_os("WAMEEDH_FRESH").is_some() {
        builder.plugin(
            tauri::plugin::Builder::<tauri::Wry>::new("fresh-start")
                .js_init_script(
                    "if (!sessionStorage.getItem('wameedh-fresh')) { localStorage.clear(); sessionStorage.setItem('wameedh-fresh', '1'); }"
                        .to_string(),
                )
                .build(),
        )
    } else {
        builder
    };

    builder
        .invoke_handler(tauri::generate_handler![quit])
        .run(tauri::generate_context!())
        .expect("the Wameedh window could not open");
}
