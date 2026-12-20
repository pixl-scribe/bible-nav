// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

mod modules;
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
        // reads them through the commands below. See src/modules/.
        .manage(modules::commands::ModuleRegistry::default())
        .manage(modules::folder::FolderState::default())
        .manage(modules::downloads::CatalogState::default())
        .manage(modules::search_index::SearchIndexes::default())
        .invoke_handler(tauri::generate_handler![
            modules::commands::module_info,
            modules::commands::lexicon_lookup,
            modules::commands::lexicon_entry,
            modules::commands::books,
            modules::commands::book_outline,
            modules::commands::ref_sids,
            modules::commands::ref_verses,
            modules::commands::text_sids,
            modules::commands::text_verses,
            modules::commands::verses_for_sids,
            modules::commands::word_suggestions,
            modules::commands::lemma_suggestions,
            modules::commands::describe_search,
            modules::commands::chapter_notes,
            modules::commands::nearest_sid,
            modules::commands::chapter_at,
            modules::folder::modules_folder_status,
            modules::folder::dismiss_modules_folder_notice,
            modules::folder::pick_modules_folder,
            modules::folder::change_modules_folder,
            modules::folder::rescan_modules,
            modules::downloads::check_for_modules,
            modules::downloads::download_module,
            modules::downloads::cancel_module_download,
            modules::downloads::delete_module_version,
            modules::downloads::open_modules_folder,
            window_frame::window_frame,
        ])
        .setup(|app| {
            // Choose the visible modules folder, install the bundled modules
            // there, and open its modules for the page.
            modules::folder::initialize(app.handle());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
