// Parla - entree lib.
// Setup Tauri (tray, audio devices, hotkeys, pipeline de
// transcription, enhancement, Power Mode, capture ecran, historique).

mod audio;
mod commands;
mod db;
mod enhancement;
mod history;
mod logging;
mod hotkeys;
mod mini_recorder;
#[cfg(target_os = "macos")]
mod mini_recorder_macos;
#[cfg(target_os = "macos")]
mod objc_exceptions_macos;
mod models;
mod notice;
mod paste;
mod power_mode;
mod review;
mod screen_context;
mod services;
mod text_processing;
mod transcription;
mod tray;
mod use_gpu;
#[cfg(windows)]
mod window_subclass;

use std::sync::Arc;

use tauri::{AppHandle, Manager};
use tracing::{info, warn};

use commands::snippets::{
    add_snippet, delete_snippet, export_snippets_csv, import_snippets_csv, list_snippets, update_snippet,
};
use commands::dictionary::{
    add_word_replacement, delete_word_replacement, export_dictionary_csv, import_dictionary_csv,
    list_word_replacements, update_word_replacement,
};
use commands::models::{
    cancel_download_whisper_model, delete_whisper_model, download_whisper_model,
    import_whisper_model, list_active_downloads, list_whisper_models,
};
use commands::recording::{
    cancel_processing, cancel_recording, get_audio_meter, is_recording, list_audio_devices, start_recording,
    stop_recording, toggle_recording_from_ui, RecorderState,
};
use commands::streaming::{StreamingRegistryState, StreamingSessionState};
use commands::settings::{
    close_to_tray_enabled, get_audio_resumption_delay, get_close_to_tray, get_hide_dock_icon,
    get_cloud_transcription_timeout, get_dictation_language, get_selected_input_device,
    get_selected_whisper_model, get_sound_feedback_enabled,
    get_system_mute_enabled, get_text_processing_settings, get_transcription_source,
    get_model_keep_alive, get_speech_threads, get_use_gpu, get_ui_language, reset_escape_hint, set_append_trailing_space,
    set_audio_resumption_delay, set_close_to_tray, set_cloud_transcription_timeout, set_hide_dock_icon,
    set_dictation_language, set_filler_words, set_model_keep_alive, set_remove_filler_words,
    set_restore_clipboard_after_paste, set_selected_input_device, set_selected_whisper_model,
    set_sound_feedback_enabled, set_system_mute_enabled,
    set_review_before_paste, set_spoken_commands, set_spoken_punctuation, set_text_formatting_enabled, set_transcription_kind, set_transcription_source, set_ui_language,
    set_speech_threads, set_use_gpu,
};
use commands::transcription::{transcribe_file, transcribe_wav, WhisperEngineState};
use commands::cloud::{
    cloud_transcribe_wav, delete_api_key, has_api_key, list_cloud_models, list_cloud_providers,
    set_api_key, verify_api_key, CloudRegistryState,
};
use commands::enhancement::{
    add_prompt, delete_prompt, get_active_prompt_id, get_custom_base_url, get_enhancement_enabled,
    get_llm_selection, get_localcli_custom_cmd, get_localcli_timeout_secs, get_ollama_base_url,
    list_extra_templates, list_llm_providers, list_ollama_models, list_prompts,
    set_active_prompt_id, set_custom_base_url, set_enhancement_enabled, set_llm_selection,
    set_localcli_custom_cmd, set_localcli_timeout_secs, set_ollama_base_url, update_prompt,
    try_enhancement, verify_llm_api_key,
};
use commands::llm_models::{
    cancel_download_gguf_model, delete_gguf_model, download_gguf_model, get_llamacpp_settings,
    get_selected_gguf, import_gguf_model, list_gguf_models, llamacpp_backend,
    set_llamacpp_settings, set_selected_gguf,
};
use commands::remove_model::remove_model_everywhere;
use commands::parakeet::{
    cancel_download_parakeet_model, delete_parakeet_model, download_parakeet_model,
    list_parakeet_models, parakeet_execution_provider,
};
use commands::permissions::{
    check_permissions, get_onboarding_completed, get_recorder_style, open_language_settings,
    open_privacy_microphone, request_accessibility_access, request_microphone_access,
    request_screen_recording_access,
    set_autostart_enabled, set_onboarding_completed, set_recorder_style,
};
use commands::power_mode::{
    add_power_config, delete_power_config, get_active_power_session, get_browser_automation_status,
    get_power_auto_restore, open_automation_settings,
    list_installed_apps, list_power_configs, power_mode_preview, reorder_power_configs,
    select_power_config, set_power_auto_restore, update_power_config,
};
use commands::history::{
    count_history, delete_history_item, history_available, export_history_csv, get_history_item, get_usage_stats,
    get_retention_settings, list_history, read_history_audio, retranscribe_history_item,
    run_history_cleanup, set_retention_settings,
    get_usage_by_day, get_usage_by_week, update_history_text,
};
use commands::metrics::get_model_performance_metrics;
use commands::screen_context::{
    capture_screen_context_preview, clear_screen_context, get_screen_context_cached,
    get_screen_context_enabled, set_screen_context_enabled,
};
use commands::vad::{
    vad_delete, vad_download, vad_get_state, vad_is_enabled, vad_is_ready, vad_set_enabled,
    VadEngineState,
};
use commands::hotkey::{
    get_hotkey_config, list_hotkey_options, reset_hotkey_config, set_hotkey_config,
    HotkeyManagerState,
};
use hotkeys::{
    keyboard_hook::install_hook,
    manager::{dispatch_loop, HotkeyManager},
};

/// Parlato : opens the folder holding parlato.log (Settings > Version), so
/// a user can attach it to a bug report.
#[tauri::command]
fn open_log_folder(app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let dir = logging::log_dir().ok_or("no log folder on this platform")?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn ping() -> &'static str {
    "pong"
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logging::init();
    // Parlato (macOS): an Objective-C exception that reaches the event loop
    // aborts the app without saying which; log them first.
    #[cfg(target_os = "macos")]
    objc_exceptions_macos::install();

    tauri::Builder::default()
        // Single-instance guard. If the user double-clicks the exe or an
        // autostart entry fires a second time while Parla is already
        // running, this plugin kicks the second instance out and tells the
        // first one to surface its main window. Prevents the "two running
        // parla.exe fight over the global hotkey hook" bug (WH_KEYBOARD_LL
        // is process-wide but Windows only lets one low-level hook "win"
        // per key event - the later hook silently swallows the event and
        // nothing fires in either process).
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
        }))
        .manage(RecorderState::default())
        .manage(WhisperEngineState::default())
        .manage(VadEngineState::default())
        .manage(CloudRegistryState::default())
        .manage(StreamingRegistryState::default())
        .manage(StreamingSessionState::default())
        .manage(enhancement::service::EnhancementState::default())
        .manage(transcription::parakeet::ParakeetEngineState::default())
        .manage(power_mode::session::PowerSessionState::default())
        .manage(screen_context::service::ScreenContextState::default())
        // ModelStoreState (dossier de modeles partage du moteur) est enregistre
        // dans le setup() ci-dessous : il a besoin de l'AppHandle pour
        // resoudre AppLocalData et lire les reglages.
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_store::Builder::new().build())
        // Argument `--minimized` ecrit dans l'entree Run du registry Windows
        // par le plugin quand l'utilisateur active l'autostart. Le setup ci-
        // dessous detecte cet argument pour demarrer Parla en tray-only (hook
        // clavier actif, fenetre cachee) plutot que d'afficher la fenetre
        // principale a chaque demarrage de Windows.
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(move |app| {
            let handle = app.handle().clone();
            commands::settings::apply_dock_icon(&handle);
            // Dossier de modeles partage (voice-engine) : ouverture, migration
            // des ids, deplacement des anciens modeles, nettoyage. Avant tout
            // ce qui peut charger un modele.
            app.manage(models::ModelStoreState(models::startup::init(&handle)));
            // Reglage "Utiliser la carte graphique" : migration de l'ancien
            // reglage, puis recherche de la carte sur un fil (jamais bloquante).
            use_gpu::init(&handle);
            // L'assistant IA du moteur (IA locale) : le client est cree ici, le
            // modele choisi se charge en arriere-plan.
            enhancement::local_ai::init(&handle);
            // Premier appel de la VAD (~7 s a froid) : paye ici, sur un fil,
            // pas pendant la premiere dictee.
            transcription::vad::spawn_warm_up(&handle);
            match db::Database::open(app.handle()) {
                Ok(db) => {
                    app.manage(db);
                    // Cleanup quotidien de l'historique (orphan sweep +
                    // prune time-based si activee).
                    history::cleanup::spawn_daily_timer(app.handle().clone());
                }
                Err(e) => warn!("Ouverture DB SQLite echec: {e}"),
            }
            // Subclasse WndProc de la main window pour neutraliser le menu
            // systeme Alt+Space (cf window_subclass.rs). Sans ca, Parla
            // intercepte Alt+Space pendant qu'il est focus et les launchers
            // globaux (Raycast, PowerToys Run) ne s'ouvrent plus.
            #[cfg(windows)]
            if let Some(main) = app.get_webview_window("main") {
                if let Ok(hwnd) = main.hwnd() {
                    window_subclass::install_main_window_subclass(hwnd.0 as isize);
                }
            }
            // La main window est creee avec `visible: false` dans tauri.conf.json
            // pour eviter le flash blanc au boot autostart. On l'affiche ici
            // sauf si l'autostart a passe `--minimized` : dans ce cas Parla
            // reste en tray-only et l'utilisateur cliquera sur l'icone tray
            // ou le menu "Open Parla" pour faire apparaitre la fenetre.
            let started_minimized = std::env::args().any(|arg| arg == "--minimized");
            if !started_minimized {
                if let Some(main) = app.get_webview_window("main") {
                    let _ = main.show();
                    let _ = main.set_focus();
                }
            }
            // Migration 0.3.2 : avant cette version, l'entree autostart du
            // registry Windows ne contenait pas l'argument `--minimized`.
            // Les utilisateurs qui avaient deja active l'autostart en 0.3.1
            // continueraient donc a voir la fenetre s'ouvrir au demarrage,
            // meme apres l'update. On re-ecrit l'entree une seule fois
            // (disable + enable) pour qu'elle inclue le flag.
            {
                use tauri_plugin_autostart::ManagerExt;
                use tauri_plugin_store::StoreExt;
                const MIGRATION_KEY: &str = "autostart_v032_migrated";
                if let Ok(store) = app.store("parla.settings.json") {
                    let already_done = store
                        .get(MIGRATION_KEY)
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    if !already_done {
                        let mgr = app.autolaunch();
                        if matches!(mgr.is_enabled(), Ok(true)) {
                            let _ = mgr.disable();
                            if let Err(e) = mgr.enable() {
                                warn!("Re-write autostart entry failed: {e}");
                            } else {
                                info!("Autostart entry refreshed with --minimized flag");
                            }
                        }
                        store.set(MIGRATION_KEY, serde_json::Value::Bool(true));
                        let _ = store.save();
                    }
                }
            }
            // Une dictee interrompue (plantage, fermeture forcee) pendant un mode
            // Power Mode a laisse ses reglages : on remet ceux d'avant.
            power_mode::session::restore_pending_baseline(&handle);
            // Identifiants de modeles cloud retires (Grok STT, AssemblyAI
            // Universal-3 Pro, Soniox v4 / v5, Cartesia Ink Whisper). Apres la
            // restauration, qui peut remettre un ancien identifiant.
            commands::settings::migrate_legacy_cloud_model_ids(&handle);
            setup_hotkeys(handle.clone());
            // Timeout batch cloud persiste (VoiceInk CloudTranscriptionSettings).
            transcription::cloud::http::set_batch_timeout_secs(
                commands::settings::cloud_timeout_secs(&handle),
            );
            // Le tray depend du hotkey manager (Toggle Recorder) : construit
            // apres setup_hotkeys.
            tray::setup(&handle)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // Close-to-tray : when the user clicks the X on the main window,
            // we hide it instead of quitting. The tray stays active with a
            // "Quit Parla" menu entry for actual exit. The behavior can be
            // disabled from Settings via the `close_to_tray` store key
            // (default: true). The recorder window is always real-closed
            // (it manages its own lifecycle via mini_recorder::close).
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() != "main" {
                    return;
                }
                let app = window.app_handle();
                if close_to_tray_enabled(app) {
                    api.prevent_close();
                    let _ = window.hide();
                    // Parlato: the first time only, tell the user the app
                    // is still running in the tray.
                    if commands::settings::take_first_tray_hide(app) {
                        tray::notify_still_running(app);
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            ping,
            open_log_folder,
            commands::delete_data::delete_all_data,
            list_audio_devices,
            start_recording,
            stop_recording,
            cancel_recording,
            get_audio_meter,
            is_recording,
            commands::recording::is_busy,
            cancel_processing,
            toggle_recording_from_ui,
            list_whisper_models,
            list_active_downloads,
            download_whisper_model,
            cancel_download_whisper_model,
            delete_whisper_model,
            import_whisper_model,
            transcribe_wav,
            transcribe_file,
            set_selected_whisper_model,
            get_selected_whisper_model,
            get_dictation_language,
            set_dictation_language,
            get_speech_threads,
            get_use_gpu,
            set_use_gpu,
            get_model_keep_alive,
            set_model_keep_alive,
            set_speech_threads,
            get_text_processing_settings,
            set_text_formatting_enabled,
            set_spoken_commands,
            set_spoken_punctuation,
            set_review_before_paste,
            set_remove_filler_words,
            set_filler_words,
            set_append_trailing_space,
            set_restore_clipboard_after_paste,
            get_close_to_tray,
            set_close_to_tray,
            get_hide_dock_icon,
            set_hide_dock_icon,
            get_system_mute_enabled,
            set_system_mute_enabled,
            get_audio_resumption_delay,
            set_audio_resumption_delay,
            get_sound_feedback_enabled,
            set_sound_feedback_enabled,
            mini_recorder::open_recorder_popover,
            mini_recorder::close_recorder_popover,
            mini_recorder::show_main_window,
            notice::take_recorder_notice,
            review::review_text,
            review::review_paste,
            review::review_cancel,
            list_word_replacements,
            add_word_replacement,
            update_word_replacement,
            delete_word_replacement,
            export_dictionary_csv,
            import_dictionary_csv,
            list_snippets,
            add_snippet,
            update_snippet,
            delete_snippet,
            export_snippets_csv,
            import_snippets_csv,
            vad_get_state,
            vad_download,
            vad_delete,
            remove_model_everywhere,
            vad_is_enabled,
            vad_set_enabled,
            vad_is_ready,
            list_cloud_providers,
            list_cloud_models,
            set_api_key,
            delete_api_key,
            has_api_key,
            verify_api_key,
            cloud_transcribe_wav,
            get_transcription_source,
            set_transcription_source,
            set_transcription_kind,
            get_enhancement_enabled,
            set_enhancement_enabled,
            list_prompts,
            add_prompt,
            update_prompt,
            delete_prompt,
            get_active_prompt_id,
            set_active_prompt_id,
            list_extra_templates,
            list_llm_providers,
            verify_llm_api_key,
            try_enhancement,
            get_llm_selection,
            set_llm_selection,
            get_ollama_base_url,
            set_ollama_base_url,
            list_ollama_models,
            get_custom_base_url,
            set_custom_base_url,
            get_localcli_custom_cmd,
            set_localcli_custom_cmd,
            get_localcli_timeout_secs,
            set_localcli_timeout_secs,
            list_gguf_models,
            download_gguf_model,
            cancel_download_gguf_model,
            delete_gguf_model,
            import_gguf_model,
            get_selected_gguf,
            set_selected_gguf,
            get_llamacpp_settings,
            set_llamacpp_settings,
            llamacpp_backend,
            list_parakeet_models,
            download_parakeet_model,
            cancel_download_parakeet_model,
            delete_parakeet_model,
            parakeet_execution_provider,
            list_power_configs,
            list_installed_apps,
            add_power_config,
            update_power_config,
            delete_power_config,
            reorder_power_configs,
            get_power_auto_restore,
            set_power_auto_restore,
            get_active_power_session,
            select_power_config,
            power_mode_preview,
            get_browser_automation_status,
            open_automation_settings,
            get_screen_context_enabled,
            set_screen_context_enabled,
            get_screen_context_cached,
            clear_screen_context,
            capture_screen_context_preview,
            list_history,
            get_history_item,
            delete_history_item,
            read_history_audio,
            retranscribe_history_item,
            count_history,
            history_available,
            get_usage_stats,
            get_usage_by_day,
            get_usage_by_week,
            update_history_text,
            export_history_csv,
            get_retention_settings,
            set_retention_settings,
            run_history_cleanup,
            get_model_performance_metrics,
            check_permissions,
            set_autostart_enabled,
            open_privacy_microphone,
            request_microphone_access,
            request_accessibility_access,
            request_screen_recording_access,
            open_language_settings,
            get_recorder_style,
            set_recorder_style,
            get_onboarding_completed,
            set_onboarding_completed,
            get_hotkey_config,
            set_hotkey_config,
            reset_hotkey_config,
            list_hotkey_options,
            get_cloud_transcription_timeout,
            set_cloud_transcription_timeout,
            get_selected_input_device,
            set_selected_input_device,
            get_ui_language,
            set_ui_language,
            reset_escape_hint,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, _event| {
            // Parlato : the local AI helper stops with the app.
            if matches!(_event, tauri::RunEvent::Exit) {
                enhancement::local_ai::shutdown();
            }
            // Parlato : on macOS, clicking the Dock icon while the window is
            // hidden (closed to the menu bar) brings the window back.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } = _event
            {
                if let Some(win) = _app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.unminimize();
                    let _ = win.set_focus();
                }
            }
        });
}

fn setup_hotkeys(app: AppHandle) {
    // Parlato : on macOS the Accessibility prompt waits for onboarding to
    // explain it; a user who finished onboarding gets it right away.
    #[cfg(target_os = "macos")]
    if commands::permissions::get_onboarding_completed(app.clone()) {
        hotkeys::keyboard_hook::allow_accessibility_prompt();
    }
    let cfg = commands::hotkey::load(&app);
    let manager = Arc::new(HotkeyManager::with_modes(
        cfg.primary.mode,
        cfg.secondary.mode,
    ));
    let rx = install_hook(
        cfg.primary.trigger,
        cfg.secondary.trigger,
        cfg.actions.as_utility_list(),
        cfg.actions.cancel_recording,
    );
    manager.set_custom_cancel(!matches!(
        cfg.actions.cancel_recording,
        hotkeys::keyboard_hook::HotkeyTrigger::None
    ));
    manager.set_double_tap(cfg.double_tap);

    info!(
        primary = ?cfg.primary.trigger,
        primary_mode = ?cfg.primary.mode,
        secondary = ?cfg.secondary.trigger,
        secondary_mode = ?cfg.secondary.mode,
        "Hook clavier bas niveau installe"
    );

    // Partage le manager avec les commandes Tauri pour pouvoir update les
    // modes a chaud quand l'utilisateur change la config dans Settings.
    app.manage(HotkeyManagerState(manager.clone()));

    let app_for_dispatch = app.clone();
    let manager_for_dispatch = manager.clone();
    std::thread::Builder::new()
        .name("parla-hotkey-dispatch".into())
        .spawn(move || {
            dispatch_loop(rx, manager_for_dispatch.clone(), move |action| {
                transcription::engine::handle_hotkey_action(
                    &app_for_dispatch,
                    &manager_for_dispatch,
                    action,
                );
            });
        })
        .expect("thread dispatch hotkey");
}
