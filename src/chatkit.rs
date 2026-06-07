use crate::RequestId;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// EN: ChatKit session returned by the ChatKit beta API.
/// 中文：ChatKit beta API 返回的 ChatKit session。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[non_exhaustive]
pub struct ChatKitSession {
    /// EN: Identifier for the ChatKit session.
    /// 中文：ChatKit session 标识符。
    pub id: String,
    /// EN: API object type, normally `chatkit.session`.
    /// 中文：API 对象类型，通常为 `chatkit.session`。
    pub object: String,
    /// EN: Unix timestamp for when the session expires.
    /// 中文：session 过期时间的 Unix 时间戳。
    pub expires_at: u64,
    /// EN: Ephemeral client secret that authenticates session requests.
    /// 中文：用于认证 session 请求的临时 client secret。
    pub client_secret: String,
    /// EN: Workflow metadata for the session.
    /// 中文：session 的 workflow 元数据。
    pub workflow: ChatKitWorkflow,
    /// EN: User identifier associated with the session.
    /// 中文：与 session 关联的用户标识符。
    pub user: String,
    /// EN: Resolved rate limit values.
    /// 中文：解析后的速率限制值。
    pub rate_limits: ChatKitSessionRateLimits,
    /// EN: Convenience copy of the per-minute request limit.
    /// 中文：每分钟请求限制的便捷副本。
    pub max_requests_per_1_minute: u64,
    /// EN: Current lifecycle state of the session.
    /// 中文：session 当前生命周期状态。
    pub status: String,
    /// EN: Resolved ChatKit feature configuration.
    /// 中文：解析后的 ChatKit 功能配置。
    pub chatkit_configuration: Value,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl ChatKitSession {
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

/// EN: Workflow metadata on a ChatKit session.
/// 中文：ChatKit session 上的 workflow 元数据。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct ChatKitWorkflow {
    /// EN: Workflow identifier.
    /// 中文：workflow 标识符。
    pub id: String,
    /// EN: Workflow version, when returned.
    /// 中文：返回的 workflow 版本。
    pub version: Option<String>,
}

/// EN: Rate limit values on a ChatKit session.
/// 中文：ChatKit session 上的速率限制值。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct ChatKitSessionRateLimits {
    /// EN: Maximum requests per one minute.
    /// 中文：每一分钟最大请求数。
    pub max_requests_per_1_minute: u64,
}
