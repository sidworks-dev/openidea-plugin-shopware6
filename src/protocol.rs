use openidea_plugin::{Error, Project};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

pub const SERVER: &str = "shopware-lsp";

pub fn request<T: DeserializeOwned>(
    project: &Project,
    method: &str,
    params: Value,
) -> Result<T, Error> {
    let response = project
        .language_server_request(SERVER, method, Some(&params.to_string()))
        .map_err(|error| match error {
            Error::NotFound(_) => Error::Failed(
                "Shopware LSP is not running. Run scripts/setup.py install, restart OpenIDEA, trust the project and open a supported file. See README.md for setup.".into(),
            ),
            other => other,
        })?;
    let value: Value = serde_json::from_str(&response)
        .map_err(|e| Error::Failed(format!("Invalid {method} response: {e}")))?;
    if value.get("code").is_some()
        && let Some(message) = value["message"].as_str()
    {
        return Err(Error::Failed(message.into()));
    }
    serde_json::from_value(value)
        .map_err(|e| Error::Failed(format!("Invalid {method} response: {e}")))
}

pub fn list(project: &Project, method: &str, params: Value) -> Result<Vec<Value>, Error> {
    // Go encodes nil result slices as null while the initial index is empty.
    let response: Option<Vec<Value>> = request(project, method, params)?;
    Ok(response.unwrap_or_default())
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub protocol_version: u32,
    pub scaffolds: Vec<Scaffold>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scaffold {
    pub family: String,
    pub kind: String,
    pub label: String,
    pub description: String,
    pub workflow: String,
    pub name_placeholder: Option<String>,
    #[serde(default)]
    pub options: Vec<Field>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Field {
    pub name: String,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub required: bool,
    pub default: Option<Value>,
    #[serde(default)]
    pub choices: Vec<String>,
}

pub fn catalog(project: &Project) -> Result<Catalog, Error> {
    let catalog: Catalog = request(project, "shopware/integration/catalog", Value::Null)?;
    if catalog.protocol_version != 1 {
        return Err(Error::Failed(format!(
            "Unsupported Shopware integration protocol {} (expected 1). Update the plugin or select a compatible server.",
            catalog.protocol_version
        )));
    }
    Ok(catalog)
}
