// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

mod commands;
mod window_frame;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();

    // Only one copy of the app may run: a second start (say, a double-click
    // on the taskbar icon) only brings the open window forward, then exits.
    // Two copies would share the modules folder, the settings and the web
    // view's data, and on Windows the second hung without a window. This
    // plugin must be registered first, before anything else starts.
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        // `Manager` gives the app handle `get_webview_window`.
        use tauri::Manager;
        if let Some(window) = app.get_webview_window("main") {
            // Errors are ignored: the window is only being shown, and a
            // window that can't be raised is no reason to stop.
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }));

    builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        // Modules are opened into this registry by Rust code only. The page
        // reads them through the commands below. See crates/core/ and src/commands/.
        .manage(bible_nav_core::modules::registry::ModuleRegistry::default())
        .manage(commands::folder::FolderState::default())
        .manage(commands::downloads::CatalogState::default())
        .manage(bible_nav_core::search::index::SearchIndexes::default())
        .invoke_handler(tauri::generate_handler![
            commands::bible::module_info,
            commands::lexicon::lexicon_lookup,
            commands::lexicon::lexicon_entry,
            commands::bible::books,
            commands::bible::book_outline,
            commands::bible::ref_sids,
            commands::bible::ref_verses,
            commands::search::text_sids,
            commands::search::text_verses,
            commands::search::verses_for_sids,
            commands::search::word_suggestions,
            commands::search::lemma_suggestions,
            commands::search::describe_search,
            commands::search::parse_search,
            commands::bible::chapter_notes,
            commands::bible::nearest_sid,
            commands::bible::chapter_at,
            commands::folder::modules_folder_status,
            commands::folder::dismiss_modules_folder_notice,
            commands::folder::pick_modules_folder,
            commands::folder::change_modules_folder,
            commands::folder::rescan_modules,
            commands::downloads::check_for_modules,
            commands::downloads::download_module,
            commands::downloads::cancel_module_download,
            commands::downloads::delete_module_version,
            commands::downloads::open_modules_folder,
            window_frame::window_frame,
        ])
        .setup(|app| {
            // Choose the visible modules folder, install the bundled modules
            // there, and open its modules for the page.
            commands::folder::initialize(app.handle());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
