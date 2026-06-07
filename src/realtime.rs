use crate::error::LingerError;
use crate::RequestId;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;

/// EN: Request body for `POST /v1/realtime/calls/{call_id}/refer`.
/// 中文：`POST /v1/realtime/calls/{call_id}/refer` 的请求体。
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct CreateRealtimeCallReferRequest {
    /// EN: SIP Refer-To URI for the transfer destination.
    /// 中文：转接目标的 SIP Refer-To URI。
    pub target_uri: String,
}

impl CreateRealtimeCallReferRequest {
    /// EN: Starts building a realtime call refer request.
    /// 中文：开始构建 realtime call refer 请求。
    pub fn builder() -> CreateRealtimeCallReferRequestBuilder {
        CreateRealtimeCallReferRequestBuilder::default()
    }
}

/// EN: Builder for realtime call refer requests.
/// 中文：realtime call refer 请求的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateRealtimeCallReferRequestBuilder {
    target_uri: Option<String>,
}

impl CreateRealtimeCallReferRequestBuilder {
    /// EN: Sets the destination URI for the SIP REFER request.
    /// 中文：设置 SIP REFER 请求的目标 URI。
    pub fn target_uri(mut self, target_uri: impl Into<String>) -> Self {
        self.target_uri = Some(target_uri.into());
        self
    }

    /// EN: Builds and validates the request.
    /// 中文：构建并校验请求。
    pub fn build(self) -> Result<CreateRealtimeCallReferRequest, LingerError> {
        Ok(CreateRealtimeCallReferRequest {
            target_uri: required_string("target_uri", self.target_uri)?,
        })
    }
}

/// EN: Request body for `POST /v1/realtime/calls/{call_id}/reject`.
/// 中文：`POST /v1/realtime/calls/{call_id}/reject` 的请求体。
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct RejectRealtimeCallRequest {
    /// EN: Optional SIP response code to send back to the caller.
    /// 中文：可选的 SIP 响应码，用于返回给呼叫方。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_code: Option<u16>,
}

impl RejectRealtimeCallRequest {
    /// EN: Starts building a realtime call reject request.
    /// 中文：开始构建 realtime call reject 请求。
    pub fn builder() -> RejectRealtimeCallRequestBuilder {
        RejectRealtimeCallRequestBuilder::default()
    }
}

/// EN: Builder for realtime call reject requests.
/// 中文：realtime call reject 请求的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RejectRealtimeCallRequestBuilder {
    status_code: Option<u16>,
}

impl RejectRealtimeCallRequestBuilder {
    /// EN: Sets the SIP response code to send back to the caller.
    /// 中文：设置返回给呼叫方的 SIP 响应码。
    pub fn status_code(mut self, status_code: u16) -> Self {
        self.status_code = Some(status_code);
        self
    }

    /// EN: Builds the request.
    /// 中文：构建请求。
    pub fn build(self) -> Result<RejectRealtimeCallRequest, LingerError> {
        Ok(RejectRealtimeCallRequest {
            status_code: self.status_code,
        })
    }
}

/// EN: Request body for `POST /v1/realtime/sessions`.
/// 中文：`POST /v1/realtime/sessions` 的请求体。
#[derive(Clone, Debug, Serialize, PartialEq)]
#[non_exhaustive]
pub struct CreateRealtimeSessionRequest {
    /// EN: Realtime model used for the session.
    /// 中文：此会话使用的 realtime 模型。
    pub model: String,
    /// EN: Forward-compatible optional session fields.
    /// 中文：前向兼容的可选会话字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl CreateRealtimeSessionRequest {
    /// EN: Starts building a realtime session request.
    /// 中文：开始构建 realtime session 请求。
    pub fn builder() -> CreateRealtimeSessionRequestBuilder {
        CreateRealtimeSessionRequestBuilder::default()
    }
}

/// EN: Builder for realtime session creation requests.
/// 中文：realtime session 创建请求的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateRealtimeSessionRequestBuilder {
    model: Option<String>,
    extra: BTreeMap<String, Value>,
}

impl CreateRealtimeSessionRequestBuilder {
    /// EN: Sets the realtime model.
    /// 中文：设置 realtime 模型。
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// EN: Adds a forward-compatible JSON field.
    /// 中文：添加一个前向兼容 JSON 字段。
    pub fn extra(mut self, name: impl Into<String>, value: Value) -> Self {
        self.extra.insert(name.into(), value);
        self
    }

    /// EN: Builds and validates the request.
    /// 中文：构建并校验请求。
    pub fn build(self) -> Result<CreateRealtimeSessionRequest, LingerError> {
        validate_extra_fields(&self.extra)?;
        Ok(CreateRealtimeSessionRequest {
            model: required_string("model", self.model)?,
            extra: self.extra,
        })
    }
}

/// EN: Request body for `POST /v1/realtime/transcription_sessions`.
/// 中文：`POST /v1/realtime/transcription_sessions` 的请求体。
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[non_exhaustive]
pub struct CreateRealtimeTranscriptionSessionRequest {
    /// EN: Forward-compatible transcription session fields.
    /// 中文：前向兼容的 transcription session 字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl CreateRealtimeTranscriptionSessionRequest {
    /// EN: Starts building a realtime transcription session request.
    /// 中文：开始构建 realtime transcription session 请求。
    pub fn builder() -> CreateRealtimeTranscriptionSessionRequestBuilder {
        CreateRealtimeTranscriptionSessionRequestBuilder::default()
    }
}

/// EN: Builder for realtime transcription session creation requests.
/// 中文：realtime transcription session 创建请求的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateRealtimeTranscriptionSessionRequestBuilder {
    extra: BTreeMap<String, Value>,
}

impl CreateRealtimeTranscriptionSessionRequestBuilder {
    /// EN: Adds a forward-compatible JSON field.
    /// 中文：添加一个前向兼容 JSON 字段。
    pub fn extra(mut self, name: impl Into<String>, value: Value) -> Self {
        self.extra.insert(name.into(), value);
        self
    }

    /// EN: Builds and validates the request.
    /// 中文：构建并校验请求。
    pub fn build(self) -> Result<CreateRealtimeTranscriptionSessionRequest, LingerError> {
        validate_extra_fields(&self.extra)?;
        Ok(CreateRealtimeTranscriptionSessionRequest { extra: self.extra })
    }
}

/// EN: Translation session config for `POST /v1/realtime/translations/client_secrets`.
/// 中文：`POST /v1/realtime/translations/client_secrets` 的 translation session 配置。
#[derive(Clone, Debug, Serialize, PartialEq)]
#[non_exhaustive]
pub struct CreateRealtimeTranslationSessionRequest {
    /// EN: Realtime translation model used for the session.
    /// 中文：此 session 使用的 realtime translation 模型。
    pub model: String,
    /// EN: Forward-compatible translation session fields.
    /// 中文：前向兼容的 translation session 字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl CreateRealtimeTranslationSessionRequest {
    /// EN: Starts building a realtime translation session request.
    /// 中文：开始构建 realtime translation session 请求。
    pub fn builder() -> CreateRealtimeTranslationSessionRequestBuilder {
        CreateRealtimeTranslationSessionRequestBuilder::default()
    }
}

/// EN: Builder for realtime translation session configs.
/// 中文：realtime translation session 配置的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateRealtimeTranslationSessionRequestBuilder {
    model: Option<String>,
    extra: BTreeMap<String, Value>,
}

impl CreateRealtimeTranslationSessionRequestBuilder {
    /// EN: Sets the realtime translation model.
    /// 中文：设置 realtime translation 模型。
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// EN: Adds a forward-compatible JSON field.
    /// 中文：添加一个前向兼容 JSON 字段。
    pub fn extra(mut self, name: impl Into<String>, value: Value) -> Self {
        self.extra.insert(name.into(), value);
        self
    }

    /// EN: Builds and validates the request.
    /// 中文：构建并校验请求。
    pub fn build(self) -> Result<CreateRealtimeTranslationSessionRequest, LingerError> {
        validate_extra_fields(&self.extra)?;
        Ok(CreateRealtimeTranslationSessionRequest {
            model: required_string("model", self.model)?,
            extra: self.extra,
        })
    }
}

/// EN: Request body for `POST /v1/realtime/translations/client_secrets`.
/// 中文：`POST /v1/realtime/translations/client_secrets` 的请求体。
#[derive(Clone, Debug, Serialize, PartialEq)]
#[non_exhaustive]
pub struct CreateRealtimeTranslationClientSecretRequest {
    /// EN: Translation session configuration.
    /// 中文：Translation session 配置。
    pub session: CreateRealtimeTranslationSessionRequest,
    /// EN: Forward-compatible client secret fields such as expiration settings.
    /// 中文：前向兼容的 client secret 字段，例如过期设置。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl CreateRealtimeTranslationClientSecretRequest {
    /// EN: Starts building a realtime translation client secret request.
    /// 中文：开始构建 realtime translation client secret 请求。
    pub fn builder() -> CreateRealtimeTranslationClientSecretRequestBuilder {
        CreateRealtimeTranslationClientSecretRequestBuilder::default()
    }
}

/// EN: Builder for realtime translation client secret requests.
/// 中文：realtime translation client secret 请求的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateRealtimeTranslationClientSecretRequestBuilder {
    session: Option<CreateRealtimeTranslationSessionRequest>,
    extra: BTreeMap<String, Value>,
}

impl CreateRealtimeTranslationClientSecretRequestBuilder {
    /// EN: Sets the translation session configuration.
    /// 中文：设置 translation session 配置。
    pub fn session(mut self, session: CreateRealtimeTranslationSessionRequest) -> Self {
        self.session = Some(session);
        self
    }

    /// EN: Adds a forward-compatible JSON field.
    /// 中文：添加一个前向兼容 JSON 字段。
    pub fn extra(mut self, name: impl Into<String>, value: Value) -> Self {
        self.extra.insert(name.into(), value);
        self
    }

    /// EN: Builds and validates the request.
    /// 中文：构建并校验请求。
    pub fn build(self) -> Result<CreateRealtimeTranslationClientSecretRequest, LingerError> {
        validate_extra_fields(&self.extra)?;
        Ok(CreateRealtimeTranslationClientSecretRequest {
            session: self
                .session
                .ok_or_else(|| LingerError::invalid_config("session is required"))?,
            extra: self.extra,
        })
    }
}

/// EN: Request body for `POST /v1/realtime/client_secrets`.
/// 中文：`POST /v1/realtime/client_secrets` 的请求体。
#[derive(Clone, Debug, Serialize, PartialEq)]
#[non_exhaustive]
pub struct CreateRealtimeClientSecretRequest {
    /// EN: Realtime or transcription session configuration.
    /// 中文：Realtime 或转录会话配置。
    pub session: RealtimeSessionConfig,
}

impl CreateRealtimeClientSecretRequest {
    /// EN: Starts building a realtime client secret creation request.
    /// 中文：开始构建 realtime client secret 创建请求。
    pub fn builder() -> CreateRealtimeClientSecretRequestBuilder {
        CreateRealtimeClientSecretRequestBuilder::default()
    }
}

/// EN: Builder for realtime client secret creation requests.
/// 中文：realtime client secret 创建请求的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateRealtimeClientSecretRequestBuilder {
    session: Option<RealtimeSessionConfig>,
}

impl CreateRealtimeClientSecretRequestBuilder {
    /// EN: Sets the session configuration.
    /// 中文：设置会话配置。
    pub fn session(mut self, session: RealtimeSessionConfig) -> Self {
        self.session = Some(session);
        self
    }

    /// EN: Builds and validates the request.
    /// 中文：构建并校验请求。
    pub fn build(self) -> Result<CreateRealtimeClientSecretRequest, LingerError> {
        Ok(CreateRealtimeClientSecretRequest {
            session: self
                .session
                .ok_or_else(|| LingerError::invalid_config("session is required"))?,
        })
    }
}

/// EN: Forward-compatible realtime session configuration.
/// 中文：前向兼容的 realtime 会话配置。
#[derive(Clone, Debug, Serialize, PartialEq)]
#[non_exhaustive]
pub struct RealtimeSessionConfig {
    /// EN: Session kind, for example `realtime` or `transcription`.
    /// 中文：会话类型，例如 `realtime` 或 `transcription`。
    #[serde(rename = "type")]
    pub kind: String,
    /// EN: Optional realtime model.
    /// 中文：可选的 realtime 模型。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// EN: Forward-compatible optional fields not yet covered by handwritten types.
    /// 中文：手写类型尚未覆盖的前向兼容可选字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl RealtimeSessionConfig {
    /// EN: Starts building a session config with the documented session type.
    /// 中文：使用文档中的会话类型开始构建会话配置。
    pub fn builder(kind: impl Into<String>) -> RealtimeSessionConfigBuilder {
        RealtimeSessionConfigBuilder {
            kind: Some(kind.into()),
            model: None,
            extra: BTreeMap::new(),
        }
    }
}

/// EN: Builder for realtime session configuration.
/// 中文：realtime 会话配置的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RealtimeSessionConfigBuilder {
    kind: Option<String>,
    model: Option<String>,
    extra: BTreeMap<String, Value>,
}

impl RealtimeSessionConfigBuilder {
    /// EN: Sets the realtime model.
    /// 中文：设置 realtime 模型。
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// EN: Adds a forward-compatible JSON field.
    /// 中文：添加一个前向兼容 JSON 字段。
    pub fn extra(mut self, name: impl Into<String>, value: Value) -> Self {
        self.extra.insert(name.into(), value);
        self
    }

    /// EN: Builds and validates the session configuration.
    /// 中文：构建并校验会话配置。
    pub fn build(self) -> Result<RealtimeSessionConfig, LingerError> {
        validate_optional_string("model", self.model.as_deref())?;
        validate_extra_fields(&self.extra)?;
        Ok(RealtimeSessionConfig {
            kind: required_string("type", self.kind)?,
            model: self.model,
            extra: self.extra,
        })
    }
}

/// EN: Realtime client secret response.
/// 中文：Realtime client secret 响应。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[non_exhaustive]
pub struct RealtimeClientSecret {
    /// EN: Ephemeral client secret value.
    /// 中文：临时 client secret 值。
    pub value: RealtimeClientSecretValue,
    /// EN: Unix timestamp for expiration, when returned.
    /// 中文：响应中存在时的过期 Unix 时间戳。
    #[serde(default)]
    pub expires_at: Option<u64>,
    /// EN: Session configuration returned by the API.
    /// 中文：API 返回的会话配置。
    #[serde(default)]
    pub session: Value,
    /// EN: Additional fields preserved for forward compatibility.
    /// 中文：为前向兼容保留的额外字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl RealtimeClientSecret {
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

/// EN: Realtime session response with an ephemeral client secret.
/// 中文：包含临时 client secret 的 realtime session 响应。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[non_exhaustive]
pub struct RealtimeSession {
    /// EN: Realtime session id.
    /// 中文：Realtime session ID。
    pub id: String,
    /// EN: API object type, normally `realtime.session`.
    /// 中文：API 对象类型，通常为 `realtime.session`。
    pub object: String,
    /// EN: Realtime model used for the session.
    /// 中文：此会话使用的 realtime 模型。
    pub model: String,
    /// EN: Ephemeral client secret for client-side Realtime authentication.
    /// 中文：用于客户端 Realtime 认证的临时 client secret。
    pub client_secret: RealtimeClientSecret,
    /// EN: Additional response fields preserved for forward compatibility.
    /// 中文：为前向兼容保留的额外响应字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl RealtimeSession {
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

/// EN: Realtime transcription session response.
/// 中文：Realtime transcription session 响应。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[non_exhaustive]
pub struct RealtimeTranscriptionSession {
    /// EN: Realtime transcription session id, when returned.
    /// 中文：返回时的 realtime transcription session ID。
    #[serde(default)]
    pub id: Option<String>,
    /// EN: API object type, normally `realtime.transcription_session`.
    /// 中文：API 对象类型，通常为 `realtime.transcription_session`。
    #[serde(default)]
    pub object: Option<String>,
    /// EN: Ephemeral client secret, when returned by the API.
    /// 中文：API 返回时的临时 client secret。
    #[serde(default)]
    pub client_secret: Option<RealtimeClientSecret>,
    /// EN: Additional response fields preserved for forward compatibility.
    /// 中文：为前向兼容保留的额外响应字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl RealtimeTranscriptionSession {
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

/// EN: Realtime translation client secret response.
/// 中文：Realtime translation client secret 响应。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[non_exhaustive]
pub struct RealtimeTranslationClientSecret {
    /// EN: Ephemeral translation client secret value.
    /// 中文：临时 translation client secret 值。
    pub value: RealtimeClientSecretValue,
    /// EN: Unix timestamp for client secret expiration.
    /// 中文：client secret 过期的 Unix 时间戳。
    pub expires_at: u64,
    /// EN: Translation session returned by the API.
    /// 中文：API 返回的 translation session。
    pub session: Value,
    /// EN: Additional response fields preserved for forward compatibility.
    /// 中文：为前向兼容保留的额外响应字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl RealtimeTranslationClientSecret {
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

/// EN: Redacted wrapper for ephemeral realtime client secret values.
/// 中文：临时 realtime client secret 值的脱敏包装。
#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(transparent)]
#[non_exhaustive]
pub struct RealtimeClientSecretValue(String);

impl RealtimeClientSecretValue {
    /// EN: Returns the raw secret value for callers that need to pass it to a client.
    /// 中文：返回原始 secret 值，供需要传给客户端的调用方使用。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for RealtimeClientSecretValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("\"<redacted>\"")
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

fn validate_extra_fields(extra: &BTreeMap<String, Value>) -> Result<(), LingerError> {
    for (key, value) in extra {
        if key.trim().is_empty() {
            return Err(LingerError::invalid_config(
                "extra field names must not be empty",
            ));
        }
        if value.is_null() {
            return Err(LingerError::invalid_config(format!(
                "extra field {key} must not be null"
            )));
        }
    }
    Ok(())
}
