//! The native shell. The whole interface is the Leptos app in `crates/ui`; this side
//! only adds what a web page can't do: the system window frame (design-rules 18.2),
//! notifications and the QR scanner on phones. Deep links and self-updates on
//! Windows and Linux are added when their keys and link domain exist.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init());

    #[cfg(mobile)]
    let builder = builder.plugin(tauri_plugin_barcode_scanner::init());

    builder
        .run(tauri::generate_context!())
        .expect("the Wameedh window could not open");
}
