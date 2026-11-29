use std::sync::LazyLock;

use async_trait::async_trait;
use tauri_plugin_log::log;

use crate::{
    adapters::system_info::get_gpu_static_info,
    application::chatbox::dynamic_variable_registry::provider::DynamicVariableProvider,
    domain::{chatbox::RenderContext, dynamic_variable::DynnamicVariableMetaData, error::IResult},
};

pub struct GpuNameProvider;
static GPU_NAME_METADATA: LazyLock<DynnamicVariableMetaData> = LazyLock::new(|| {
    DynnamicVariableMetaData::new(
        "gpu_name",
        "NVIDIA GeForce RTX 5070 Ti",
        "${gpu_name(2)} will show the second name of GPU",
    )
});

#[async_trait]
impl DynamicVariableProvider for GpuNameProvider {
    fn metadata(&self) -> &DynnamicVariableMetaData {
        &GPU_NAME_METADATA
    }

    async fn evaluate(&self, ctx: &RenderContext) -> IResult<String> {
        let index = ctx
            .arguments()
            .get(0)
            .map(|s| {
                s.parse::<usize>()
                    .inspect_err(|e| {
                        log::warn!("[GpuNameProvider] parse args={s} err={e}");
                    })
                    .unwrap_or(0usize)
            })
            .unwrap_or(0usize);
        Ok(get_gpu_static_info()
            .await
            .get(index)
            .map(|x| x.name().to_string())
            .unwrap_or_default())
    }
}
