use async_trait::async_trait;

use crate::domain::{
    chatbox::RenderContext, dynamic_variable::DynnamicVariableMetaData, error::IResult,
};

#[async_trait]
pub trait DynamicVariableProvider {
    fn metadata(&self) -> &DynnamicVariableMetaData;

    async fn evaluate(&self, ctx: &RenderContext) -> IResult<String>;
}
