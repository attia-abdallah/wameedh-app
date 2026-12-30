fn main() {
    // The page's questions to src-tauri/android/NotesPlugin.kt (P2.15).
    let notes = tauri_build::InlinedPlugin::new()
        .commands(&["address", "pressed", "leave"])
        .default_permission(tauri_build::DefaultPermissionRule::AllowAllCommands);
    tauri_build::try_build(tauri_build::Attributes::new().plugin("notes", notes))
        .expect("Tauri's build step");
}
