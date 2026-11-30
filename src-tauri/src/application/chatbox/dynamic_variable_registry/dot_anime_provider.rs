use std::sync::LazyLock;

use async_trait::async_trait;

use crate::{
    application::chatbox::dynamic_variable_registry::provider::DynamicVariableProvider,
    domain::{chatbox::RenderContext, dynamic_variable::DynnamicVariableMetaData, error::IResult},
};

pub struct DotAnimeProvider;
static DOT_ANIME_METADATA: LazyLock<DynnamicVariableMetaData> = LazyLock::new(|| {
    DynnamicVariableMetaData::new("dot", ".....", "${dot} will play from '.' to '.....' ")
});

#[async_trait]
impl DynamicVariableProvider for DotAnimeProvider {
    fn metadata(&self) -> &DynnamicVariableMetaData {
        &DOT_ANIME_METADATA
    }

    async fn evaluate(&self, ctx: &RenderContext) -> IResult<String> {
        Ok(".".repeat(if ctx.is_repeating() {
            ctx.template_tick() + 1
        } else {
            5
        }))
    }
}
