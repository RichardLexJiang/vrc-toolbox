use std::sync::LazyLock;

use async_trait::async_trait;
use chrono::Local;

use crate::{
    application::chatbox::dynamic_variable_registry::provider::DynamicVariableProvider,
    domain::{chatbox::RenderContext, dynamic_variable::DynnamicVariableMetaData, error::IResult},
};

pub struct LocalTimeProvider;
static LOCAL_TIME_METADATA: LazyLock<DynnamicVariableMetaData> = LazyLock::new(|| {
    DynnamicVariableMetaData::new(
        "local_time",
        "20:56:59",
        "Current local time in the format you want, example format: ${local_time(\"%Y-%m-%d %H:%M:%S\")}",
    )
});

#[async_trait]
impl DynamicVariableProvider for LocalTimeProvider {
    fn metadata(&self) -> &DynnamicVariableMetaData {
        &LOCAL_TIME_METADATA
    }

    async fn evaluate(&self, ctx: &RenderContext) -> IResult<String> {
        let format = match ctx
            .arguments()
            .get(0)
            .map(|s| s.trim_matches(|c: char| c == '\"' || c.is_whitespace()))
            .filter(|value| !value.is_empty())
        {
            None => "%H:%M:%S",
            Some(f) => f,
        };
        Ok(Local::now().format(format).to_string())
    }
}
