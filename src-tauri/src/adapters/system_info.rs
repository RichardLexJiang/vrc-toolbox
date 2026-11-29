use std::{
    error::Error,
    sync::{Arc, Mutex, OnceLock},
};

use sysinfo::System;
use tauri_plugin_log::log;
use tokio::sync::OnceCell;

use crate::domain::{
    error::{IError, IResult},
    system_info::GpuStaticInfo,
};

static SYS: OnceLock<Option<Arc<Mutex<System>>>> = OnceLock::new();

pub fn get_system() -> IResult<Arc<Mutex<System>>> {
    SYS.get_or_init(|| match System::new() {
        Ok(s) => Some(Arc::new(Mutex::new(s))),
        Err(_) => None,
    })
    .clone()
    .ok_or_else(|| IError::SystemInfo(format!("failed to fetch system info")))
}

pub fn get_system_info<F, T>(f: F) -> IResult<T>
where
    F: Fn(std::sync::MutexGuard<'_, System>) -> IResult<T>,
{
    let lock = get_system()?;
    f(lock.lock().map_err(|e| lock_error(e))?)
}

fn lock_error(e: impl Error) -> IError {
    IError::SystemInfo(format!("failed to fetch system info lock:{e}"))
}

static GPU_STATIC_INFO: OnceCell<Arc<Vec<GpuStaticInfo>>> = OnceCell::const_new();
pub async fn get_gpu_static_info() -> Arc<Vec<GpuStaticInfo>> {
    GPU_STATIC_INFO
        .get_or_init(|| async {
            let infos = wgpu::Instance::new(
                wgpu::InstanceDescriptor::new_without_display_handle_from_env(),
            )
            .enumerate_adapters(wgpu::Backends::all())
            .await
            .into_iter()
            .map(|a| {
                let info = a.get_info();
                GpuStaticInfo::new(
                    info.name,
                    info.vendor,
                    info.device,
                    info.device_type,
                    info.backend.to_string(),
                    info.driver,
                )
            })
            .collect::<Vec<_>>();
            log::info!("gpu infos={infos:?}");
            Arc::new(infos)
        })
        .await
        .clone()
}
