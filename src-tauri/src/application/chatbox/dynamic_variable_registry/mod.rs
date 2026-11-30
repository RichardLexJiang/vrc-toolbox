use std::{
    error::Error,
    sync::{Arc, Mutex, OnceLock},
};

use crate::{
    application::chatbox::dynamic_variable_registry::{
        dot_anime_provider::DotAnimeProvider,
        gpu_info_provider::GpuNameProvider,
        provider::DynamicVariableProvider,
        registry::DynamicVariableRegistry,
        system_info_provider::{
            CpuPercentUsageProvider, MemoryPercentUsageProvider, TotalRamMemoryProvider,
            UsedRamMemoryProvider,
        },
        time_info_provider::LocalTimeProvider,
    },
    domain::{
        chatbox::RenderContext,
        dynamic_variable::DynamicVariableDescription,
        error::{IError, IResult},
    },
};

pub(crate) mod dot_anime_provider;
pub(crate) mod gpu_info_provider;
pub(crate) mod provider;
pub(crate) mod registry;
pub(crate) mod system_info_provider;
pub(crate) mod time_info_provider;

static GLOBAL_DYNAMIC_VARIABLE_REGISTRY: OnceLock<Arc<Mutex<DynamicVariableRegistry>>> =
    OnceLock::new();

pub async fn provide_value(key: &str, ctx: RenderContext) -> IResult<String> {
    let provider = global_dynamic_variable_registry()
        .lock()
        .map_err(lock_error)?
        .get_provider(key)?;
    provider.evaluate(&ctx).await
}

pub fn supported_dynamic_var_list() -> IResult<Vec<DynamicVariableDescription>> {
    global_dynamic_variable_registry()
        .lock()
        .map(|r| r.supported_dynamic_var_list())
        .map_err(lock_error)
}

pub fn global_dynamic_variable_registry() -> Arc<Mutex<DynamicVariableRegistry>> {
    GLOBAL_DYNAMIC_VARIABLE_REGISTRY
        .get_or_init(|| Arc::new(Mutex::new(initial_global_register())))
        .clone()
}

fn initial_global_register() -> DynamicVariableRegistry {
    let list: Vec<Arc<dyn DynamicVariableProvider + Send + Sync>> = vec![
        Arc::new(CpuPercentUsageProvider),
        Arc::new(MemoryPercentUsageProvider),
        Arc::new(UsedRamMemoryProvider),
        Arc::new(TotalRamMemoryProvider),
        Arc::new(LocalTimeProvider),
        Arc::new(GpuNameProvider),
        Arc::new(DotAnimeProvider),
    ];

    let mut x = DynamicVariableRegistry::new();
    for ele in list {
        x.insert_provider(ele);
    }
    x
}

fn lock_error(e: impl Error) -> IError {
    IError::DynamicVariableRegistryLockFailed(format!("Lock error={e:?}"))
}
