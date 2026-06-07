use crate::error::LingerError;
use crate::RequestId;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// EN: Request body for `POST /v1/assistants`.
/// 中文：`POST /v1/assistants` 的请求体。
#[derive(Clone, Debug, Serialize, PartialEq)]
#[non_exhaustive]
pub struct CreateAssistantRequest {
    /// EN: Assistant model id.
    /// 中文：Assistant 使用的模型 ID。
    pub model: String,
    /// EN: Optional assistant name.
    /// 中文：可选的 Assistant 名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// EN: Optional assistant description.
    /// 中文：可选的 Assistant 描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// EN: Optional assistant instructions.
    /// 中文：可选的 Assistant 指令。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// EN: Tool descriptors available to the assistant.
    /// 中文：Assistant 可用的工具描述。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<Value>,
    /// EN: Optional metadata.
    /// 中文：可选元数据。
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: BTreeMap<String, String>,
    /// EN: Forward-compatible optional fields not yet covered by handwritten types.
    /// 中文：手写类型尚未覆盖的前向兼容可选字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl CreateAssistantRequest {
    /// EN: Starts building an Assistant creation request.
    /// 中文：开始构建 Assistant 创建请求。
    pub fn builder() -> CreateAssistantRequestBuilder {
        CreateAssistantRequestBuilder::default()
    }
}

/// EN: Builder for Assistant creation requests.
/// 中文：Assistant 创建请求的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateAssistantRequestBuilder {
    model: Option<String>,
    name: Option<String>,
    description: Option<String>,
    instructions: Option<String>,
    tools: Vec<Value>,
    metadata: BTreeMap<String, String>,
    extra: BTreeMap<String, Value>,
}

impl CreateAssistantRequestBuilder {
    /// EN: Sets the Assistant model id.
    /// 中文：设置 Assistant 模型 ID。
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// EN: Sets the optional Assistant name.
    /// 中文：设置可选的 Assistant 名称。
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// EN: Sets the optional Assistant description.
    /// 中文：设置可选的 Assistant 描述。
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// EN: Sets the optional Assistant instructions.
    /// 中文：设置可选的 Assistant 指令。
    pub fn instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }

    /// EN: Adds a tool descriptor.
    /// 中文：添加一个工具描述。
    pub fn tool(mut self, tool: Value) -> Self {
        self.tools.push(tool);
        self
    }

    /// EN: Replaces the tool descriptor list.
    /// 中文：替换工具描述列表。
    pub fn tools(mut self, tools: impl IntoIterator<Item = Value>) -> Self {
        self.tools = tools.into_iter().collect();
        self
    }

    /// EN: Adds a metadata key/value pair.
    /// 中文：添加一个元数据键值对。
    pub fn metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// EN: Adds a forward-compatible JSON field.
    /// 中文：添加前向兼容的 JSON 字段。
    pub fn extra(mut self, name: impl Into<String>, value: Value) -> Self {
        self.extra.insert(name.into(), value);
        self
    }

    /// EN: Builds and validates the request.
    /// 中文：构建并校验请求。
    pub fn build(self) -> Result<CreateAssistantRequest, LingerError> {
        let model = required_string("model", self.model)?;
        validate_optional_string("name", self.name.as_deref())?;
        validate_optional_string("description", self.description.as_deref())?;
        validate_optional_string("instructions", self.instructions.as_deref())?;
        if self.tools.iter().any(Value::is_null) {
            return Err(LingerError::invalid_config("tools must not contain null"));
        }
        for key in self.metadata.keys() {
            if key.trim().is_empty() {
                return Err(LingerError::invalid_config(
                    "metadata keys must not be empty",
                ));
            }
        }
        Ok(CreateAssistantRequest {
            model,
            name: self.name,
            description: self.description,
            instructions: self.instructions,
            tools: self.tools,
            metadata: self.metadata,
            extra: self.extra,
        })
    }
}

/// EN: Request body for `POST /v1/assistants/{assistant_id}`.
/// 中文：`POST /v1/assistants/{assistant_id}` 的请求体。
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[non_exhaustive]
pub struct ModifyAssistantRequest {
    /// EN: Optional replacement model id.
    /// 中文：可选的替换模型 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// EN: Optional assistant name.
    /// 中文：可选的 Assistant 名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// EN: Optional assistant description.
    /// 中文：可选的 Assistant 描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// EN: Optional assistant instructions.
    /// 中文：可选的 Assistant 指令。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// EN: Tool descriptors available to the assistant.
    /// 中文：Assistant 可用的工具描述。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<Value>,
    /// EN: Optional metadata replacement.
    /// 中文：可选的元数据替换。
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: BTreeMap<String, String>,
    /// EN: Forward-compatible optional fields not yet covered by handwritten types.
    /// 中文：手写类型尚未覆盖的前向兼容可选字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl ModifyAssistantRequest {
    /// EN: Starts building an Assistant modify request.
    /// 中文：开始构建 Assistant 修改请求。
    pub fn builder() -> ModifyAssistantRequestBuilder {
        ModifyAssistantRequestBuilder::default()
    }
}

/// EN: Builder for Assistant modify requests.
/// 中文：Assistant 修改请求的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ModifyAssistantRequestBuilder {
    model: Option<String>,
    name: Option<String>,
    description: Option<String>,
    instructions: Option<String>,
    tools: Vec<Value>,
    metadata: BTreeMap<String, String>,
    extra: BTreeMap<String, Value>,
}

impl ModifyAssistantRequestBuilder {
    /// EN: Sets the optional replacement model id.
    /// 中文：设置可选的替换模型 ID。
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// EN: Sets the optional Assistant name.
    /// 中文：设置可选的 Assistant 名称。
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// EN: Sets the optional Assistant description.
    /// 中文：设置可选的 Assistant 描述。
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// EN: Sets the optional Assistant instructions.
    /// 中文：设置可选的 Assistant 指令。
    pub fn instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }

    /// EN: Adds a tool descriptor.
    /// 中文：添加一个工具描述。
    pub fn tool(mut self, tool: Value) -> Self {
        self.tools.push(tool);
        self
    }

    /// EN: Replaces the tool descriptor list.
    /// 中文：替换工具描述列表。
    pub fn tools(mut self, tools: impl IntoIterator<Item = Value>) -> Self {
        self.tools = tools.into_iter().collect();
        self
    }

    /// EN: Adds a metadata key/value pair.
    /// 中文：添加一个元数据键值对。
    pub fn metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// EN: Adds a forward-compatible JSON field.
    /// 中文：添加前向兼容的 JSON 字段。
    pub fn extra(mut self, name: impl Into<String>, value: Value) -> Self {
        self.extra.insert(name.into(), value);
        self
    }

    /// EN: Builds and validates the request.
    /// 中文：构建并校验请求。
    pub fn build(self) -> Result<ModifyAssistantRequest, LingerError> {
        validate_optional_string("model", self.model.as_deref())?;
        validate_optional_string("name", self.name.as_deref())?;
        validate_optional_string("description", self.description.as_deref())?;
        validate_optional_string("instructions", self.instructions.as_deref())?;
        if self.tools.iter().any(Value::is_null) {
            return Err(LingerError::invalid_config("tools must not contain null"));
        }
        for key in self.metadata.keys() {
            if key.trim().is_empty() {
                return Err(LingerError::invalid_config(
                    "metadata keys must not be empty",
                ));
            }
        }
        Ok(ModifyAssistantRequest {
            model: self.model,
            name: self.name,
            description: self.description,
            instructions: self.instructions,
            tools: self.tools,
            metadata: self.metadata,
            extra: self.extra,
        })
    }
}

/// EN: Assistant object returned by the Assistants API.
/// 中文：Assistants API 返回的 Assistant 对象。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[non_exhaustive]
pub struct Assistant {
    /// EN: Assistant id.
    /// 中文：Assistant ID。
    pub id: String,
    /// EN: API object type.
    /// 中文：API 对象类型。
    pub object: String,
    /// EN: Unix timestamp for creation.
    /// 中文：创建时间的 Unix 时间戳。
    pub created_at: u64,
    /// EN: Assistant model id.
    /// 中文：Assistant 模型 ID。
    pub model: String,
    /// EN: Assistant name, when returned.
    /// 中文：Assistant 名称，如响应中存在。
    #[serde(default)]
    pub name: Option<String>,
    /// EN: Assistant description, when returned.
    /// 中文：Assistant 描述，如响应中存在。
    #[serde(default)]
    pub description: Option<String>,
    /// EN: Assistant instructions, when returned.
    /// 中文：Assistant 指令，如响应中存在。
    #[serde(default)]
    pub instructions: Option<String>,
    /// EN: Tool descriptors returned by the API.
    /// 中文：API 返回的工具描述。
    #[serde(default)]
    pub tools: Vec<Value>,
    /// EN: Metadata returned by the API.
    /// 中文：API 返回的元数据。
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
    /// EN: Response format returned by the API, when present.
    /// 中文：API 返回的响应格式，如存在。
    #[serde(default)]
    pub response_format: Option<Value>,
    /// EN: Temperature returned by the API, when present.
    /// 中文：API 返回的 temperature，如存在。
    #[serde(default)]
    pub temperature: Option<f64>,
    /// EN: Top-p returned by the API, when present.
    /// 中文：API 返回的 top_p，如存在。
    #[serde(default)]
    pub top_p: Option<f64>,
    /// EN: Additional fields preserved for forward compatibility.
    /// 中文：为前向兼容保留的额外字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl Assistant {
    pub(crate) fn with_request_id(mut self, request_id: Option<RequestId>) -> Self {
        self.request_id = request_id;
        self
    }

    /// EN: Returns the OpenAI request id, when present.
    /// 中文：返回 OpenAI 请求 ID，如存在。
    pub fn request_id(&self) -> Option<&RequestId> {
        self.request_id.as_ref()
    }
}

/// EN: Paginated Assistant list returned by the Assistants API.
/// 中文：Assistants API 返回的分页 Assistant 列表。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[non_exhaustive]
pub struct AssistantPage {
    /// EN: API list object type.
    /// 中文：API 列表对象类型。
    pub object: String,
    /// EN: Assistants on this page.
    /// 中文：本页 Assistant。
    #[serde(default)]
    pub data: Vec<Assistant>,
    /// EN: First Assistant id on this page.
    /// 中文：本页第一个 Assistant ID。
    #[serde(default)]
    pub first_id: Option<String>,
    /// EN: Last Assistant id on this page.
    /// 中文：本页最后一个 Assistant ID。
    #[serde(default)]
    pub last_id: Option<String>,
    /// EN: Whether more Assistants are available.
    /// 中文：是否还有更多 Assistant。
    pub has_more: bool,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl AssistantPage {
    pub(crate) fn with_request_id(mut self, request_id: Option<RequestId>) -> Self {
        self.request_id = request_id;
        self
    }

    /// EN: Returns the OpenAI request id, when present.
    /// 中文：返回 OpenAI 请求 ID，如存在。
    pub fn request_id(&self) -> Option<&RequestId> {
        self.request_id.as_ref()
    }
}

/// EN: Deletion result returned by the Assistants API.
/// 中文：Assistants API 返回的删除结果。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct AssistantDeletion {
    /// EN: Deleted Assistant id.
    /// 中文：已删除的 Assistant ID。
    pub id: String,
    /// EN: API object type.
    /// 中文：API 对象类型。
    pub object: String,
    /// EN: Whether the Assistant was deleted.
    /// 中文：Assistant 是否已删除。
    pub deleted: bool,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl AssistantDeletion {
    pub(crate) fn with_request_id(mut self, request_id: Option<RequestId>) -> Self {
        self.request_id = request_id;
        self
    }

    /// EN: Returns the OpenAI request id, when present.
    /// 中文：返回 OpenAI 请求 ID，如存在。
    pub fn request_id(&self) -> Option<&RequestId> {
        self.request_id.as_ref()
    }
}

fn required_string(name: &str, value: Option<String>) -> Result<String, LingerError> {
    value
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| LingerError::invalid_config(format!("{name} is required")))
}

fn validate_optional_string(name: &str, value: Option<&str>) -> Result<(), LingerError> {
    if value.is_some_and(|value| value.trim().is_empty()) {
        return Err(LingerError::invalid_config(format!(
            "{name} must not be empty"
        )));
    }
    Ok(())
}
