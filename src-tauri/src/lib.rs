// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

mod modules;
mod window_frame;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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
