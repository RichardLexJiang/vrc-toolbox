use std::sync::LazyLock;

use async_trait::async_trait;

use crate::{
    adapters::system_info::get_system_info,
    application::chatbox::dynamic_variable_registry::provider::DynamicVariableProvider,
    domain::{chatbox::RenderContext, dynamic_variable::DynnamicVariableMetaData, error::IResult},
};

pub struct CpuPercentUsageProvider;
static CPU_PERCENT_USAGE_METADATA: LazyLock<DynnamicVariableMetaData> = LazyLock::new(|| {
    DynnamicVariableMetaData::new(
        "cpu_usage",
        "42%",
        "${cpu_usage} Overall system CPU usage as a percentage.",
    )
});
#[async_trait]
impl DynamicVariableProvider for CpuPercentUsageProvider {
    fn metadata(&self) -> &DynnamicVariableMetaData {
        &CPU_PERCENT_USAGE_METADATA
    }

    async fn evaluate(&self, _: &RenderContext) -> IResult<String> {
        get_system_info(|mut s| {
            s.refresh_cpu_usage();
            Ok(s.global_cpu_usage())
        })
        .map(|v| format!("{:.0}%", v))
    }
}

pub struct MemoryPercentUsageProvider;
static MEMORY_PERCENT_USAGE_METADATA: LazyLock<DynnamicVariableMetaData> = LazyLock::new(|| {
    DynnamicVariableMetaData::new(
        "memory_usage",
        "68%",
        "Used physical memory as a percentage of total RAM.",
    )
});
#[async_trait]
impl DynamicVariableProvider for MemoryPercentUsageProvider {
    fn metadata(&self) -> &DynnamicVariableMetaData {
        &MEMORY_PERCENT_USAGE_METADATA
    }

    async fn evaluate(&self, _: &RenderContext) -> IResult<String> {
        get_system_info(|mut s| {
            s.refresh_memory();
            Ok((s.used_memory() as f64) / (s.total_memory() as f64))
        })
        .map(|v| format!("{:.0}%", v * 100.0))
    }
}

pub struct UsedRamMemoryProvider;
static USED_RAM_MEMORY_METADATA: LazyLock<DynnamicVariableMetaData> = LazyLock::new(|| {
    DynnamicVariableMetaData::new("used_ram", "16.5", "Currently used physical memory in GiB.")
});
#[async_trait]
impl DynamicVariableProvider for UsedRamMemoryProvider {
    fn metadata(&self) -> &DynnamicVariableMetaData {
        &USED_RAM_MEMORY_METADATA
    }

    async fn evaluate(&self, _: &RenderContext) -> IResult<String> {
        get_system_info(|mut s| {
            s.refresh_memory();
            Ok(s.used_memory())
        })
        .map(|v| format!("{:.1}", (v as f64) / 1024.0 / 1024.0 / 1024.0))
    }
}

pub struct TotalRamMemoryProvider;
static TOTAL_RAM_MEMORY_METADATA: LazyLock<DynnamicVariableMetaData> = LazyLock::new(|| {
    DynnamicVariableMetaData::new("total_ram", "32.1", "Total physical memory in GiB.")
});
#[async_trait]
impl DynamicVariableProvider for TotalRamMemoryProvider {
    fn metadata(&self) -> &DynnamicVariableMetaData {
        &TOTAL_RAM_MEMORY_METADATA
    }

    async fn evaluate(&self, _: &RenderContext) -> IResult<String> {
        get_system_info(|mut s| {
            s.refresh_memory();
            Ok(s.total_memory())
        })
        .map(|v| format!("{:.1}", (v as f64) / 1024.0 / 1024.0 / 1024.0))
    }
}
