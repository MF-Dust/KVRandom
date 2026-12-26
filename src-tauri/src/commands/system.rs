use std::process::Command;
use tauri::{AppHandle, Manager};

use crate::admin::{create_admin_startup_task_impl, is_process_elevated, request_admin_relaunch};
use crate::config::ADMIN_TASK_DEFAULT_NAME;
use crate::error::{AppError, AppResult};
use crate::models::{ApiResult, AppInfo, UpdateResult};
use crate::state::{refresh_config, AppState};
use crate::update::check_update_from_main;

#[tauri::command]
pub(crate) async fn get_app_info(app: AppHandle) -> AppResult<AppInfo> {
    tauri::async_runtime::spawn_blocking(move || {
        Ok::<_, AppError>(AppInfo {
            version: app.package_info().version.to_string(),
            is_debug_mode: cfg!(debug_assertions),
            is_admin: is_process_elevated(),
            exe_path: std::env::current_exe()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
        })
    })
    .await?
}

#[tauri::command]
pub(crate) async fn check_update(app: AppHandle) -> AppResult<UpdateResult> {
    Ok(check_update_from_main(&app.package_info().version.to_string()).await)
}

#[tauri::command]
pub(crate) async fn request_admin_elevation(app: AppHandle) -> AppResult<ApiResult> {
    tauri::async_runtime::spawn_blocking(move || -> AppResult<ApiResult> {
        let state = app.state::<AppState>();
        if is_process_elevated() {
            return Ok(ApiResult {
                ok: true,
                message: "已经以管理员权限运行啦～".to_string(),
                detail: None,
                restart_required: None,
            });
        }
        let result = request_admin_relaunch();
        if result.ok {
            state
                .inner
                .lock()
                .map_err(|_| AppError::state_locked())?
                .is_quitting = true;
            let app_clone = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(150));
                app_clone.exit(0);
            });
        }
        Ok(result)
    })
    .await?
}

fn open_url_in_system_browser(url: &str) -> Result<(), String> {
    let parsed = reqwest::Url::parse(url).map_err(|_| "链接格式不正确".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err("只允许打开 http/https 链接".to_string());
    }

    #[cfg(target_os = "windows")]
    let result = Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", parsed.as_str()])
        .spawn();
    #[cfg(target_os = "macos")]
    let result = Command::new("open").arg(parsed.as_str()).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let result = Command::new("xdg-open").arg(parsed.as_str()).spawn();

    result
        .map(|_| ())
        .map_err(|error| format!("打开系统浏览器失败啦: {error}"))
}

#[tauri::command]
pub(crate) async fn open_external_url(url: String) -> AppResult<()> {
    tauri::async_runtime::spawn_blocking(move || -> AppResult<()> {
        open_url_in_system_browser(&url).map_err(AppError::Other)?;
        Ok(())
    })
    .await?
}

#[tauri::command]
pub(crate) async fn create_admin_startup_task(
    app: AppHandle,
    exe_path: String,
    task_name: String,
) -> AppResult<ApiResult> {
    tauri::async_runtime::spawn_blocking(move || -> AppResult<ApiResult> {
        let state = app.state::<AppState>();
        let result = create_admin_startup_task_impl(&task_name, &exe_path);
        if result.ok {
            let _write_guard = state
                .config_write
                .lock()
                .map_err(|_| AppError::state_locked())?;
            let mut config = refresh_config(&app, &state)?;
            config.web_config.admin_auto_start_enabled = true;
            config.web_config.admin_auto_start_path = exe_path.trim().to_string();
            config.web_config.admin_auto_start_task_name = if task_name.trim().is_empty() {
                ADMIN_TASK_DEFAULT_NAME.to_string()
            } else {
                task_name.trim().to_string()
            };
            crate::config::save_config(&app, &config)?;
            let config_signature = crate::config::current_config_signature(&app).ok().flatten();
            let mut guard = state.inner.lock().map_err(|_| AppError::state_locked())?;
            guard.apply_config(config, config_signature, true);
        }
        Ok(result)
    })
    .await?
}
