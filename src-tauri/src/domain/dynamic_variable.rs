use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DynamicVariableDescription {
    pub token: String,
    pub example_value: String,
    pub description: String,
}

impl DynamicVariableDescription {
    pub fn new(
        token: impl Into<String>,
        example_value: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            token: token.into(),
            example_value: example_value.into(),
            description: description.into(),
        }
    }
}

impl From<&DynnamicVariableMetaData> for DynamicVariableDescription {
    fn from(value: &DynnamicVariableMetaData) -> Self {
        Self::new(value.key(), value.example_value(), value.description())
    }
}

#[derive(Clone, Debug)]
pub struct DynnamicVariableMetaData {
    key: String,
    example_value: String,
    description: String,
}

impl DynnamicVariableMetaData { 
    pub fn new(
        key: impl Into<String>,
        example_value: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            example_value: example_value.into(),
            description: description.into(),
        }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn example_value(&self) -> &str {
        &self.example_value
    }

    pub fn description(&self) -> &str {
        &self.description
    }
}
