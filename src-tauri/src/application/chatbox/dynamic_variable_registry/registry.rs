use std::{collections::HashMap, sync::Arc};

use crate::{
    application::chatbox::dynamic_variable_registry::provider::DynamicVariableProvider,
    domain::{
        dynamic_variable::DynamicVariableDescription,
        error::{IError, IResult},
    },
};

pub struct DynamicVariableRegistry {
    providers: HashMap<String, Arc<dyn DynamicVariableProvider + Send + Sync>>,
}

impl DynamicVariableRegistry {
    pub fn new() -> Self {
        Self {
            providers: HashMap::new(),
        }
    }

    pub fn supported_dynamic_var_list(&self) -> Vec<DynamicVariableDescription> {
        self.providers
            .iter()
            .map(|(_, entry)| DynamicVariableDescription::from(entry.metadata()))
            .collect()
    }

    pub fn insert_provider(&mut self, provider: Arc<dyn DynamicVariableProvider + Send + Sync>) {
        let _ = self
            .providers
            .insert(provider.metadata().key().to_string(), provider);
    }

    pub fn get_provider(
        &self,
        key: &str,
    ) -> IResult<Arc<dyn DynamicVariableProvider + Send + Sync>> {
        self.providers
            .get(key)
            .map(Clone::clone)
            .ok_or(IError::DynamicVariableProviderNotExist(format!(
                "provider key={key} doesn't exist"
            )))
    }
}
