use crate::transport::BodyStream;
use crate::LingerError;
use crate::RequestId;
use serde::{Deserialize, Serialize};

/// EN: Skill metadata returned by the Skills API.
/// 中文：Skills API 返回的 skill 元数据。
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct Skill {
    /// EN: Unique skill identifier.
    /// 中文：唯一 skill 标识符。
    pub id: String,
    /// EN: API object type, normally `skill`.
    /// 中文：API 对象类型，通常为 `skill`。
    pub object: String,
    /// EN: Skill name.
    /// 中文：Skill 名称。
    pub name: String,
    /// EN: Skill description.
    /// 中文：Skill 描述。
    pub description: String,
    /// EN: Unix timestamp for creation.
    /// 中文：创建时间的 Unix 时间戳。
    pub created_at: u64,
    /// EN: Default skill version.
    /// 中文：默认 skill 版本。
    pub default_version: String,
    /// EN: Latest skill version.
    /// 中文：最新 skill 版本。
    pub latest_version: String,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl Skill {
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

/// EN: Page of skills returned by `GET /v1/skills`.
/// 中文：`GET /v1/skills` 返回的 skill 分页。
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct SkillPage {
    /// EN: API list object type.
    /// 中文：API 列表对象类型。
    pub object: String,
    /// EN: Skills on this page.
    /// 中文：本页 skill。
    #[serde(default)]
    pub data: Vec<Skill>,
    /// EN: First skill id on this page.
    /// 中文：本页第一个 skill ID。
    #[serde(default)]
    pub first_id: Option<String>,
    /// EN: Last skill id on this page.
    /// 中文：本页最后一个 skill ID。
    #[serde(default)]
    pub last_id: Option<String>,
    /// EN: Whether more skills are available.
    /// 中文：是否还有更多 skill。
    pub has_more: bool,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl SkillPage {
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

/// EN: Request body for `POST /v1/skills/{skill_id}`.
/// 中文：`POST /v1/skills/{skill_id}` 的请求体。
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct UpdateSkillRequest {
    /// EN: Skill version number to set as the default.
    /// 中文：要设置为默认版本的 skill version 编号。
    pub default_version: String,
}

impl UpdateSkillRequest {
    /// EN: Returns a builder for skill update requests.
    /// 中文：返回 skill update 请求的构建器。
    pub fn builder() -> UpdateSkillRequestBuilder {
        UpdateSkillRequestBuilder::default()
    }
}

/// EN: Builder for `UpdateSkillRequest`.
/// 中文：`UpdateSkillRequest` 的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct UpdateSkillRequestBuilder {
    default_version: Option<String>,
}

impl UpdateSkillRequestBuilder {
    /// EN: Sets the skill version number to make default.
    /// 中文：设置要作为默认版本的 skill version 编号。
    pub fn default_version(mut self, default_version: impl Into<String>) -> Self {
        self.default_version = Some(default_version.into());
        self
    }

    /// EN: Builds a validated skill update request.
    /// 中文：构建经过校验的 skill update 请求。
    pub fn build(self) -> Result<UpdateSkillRequest, LingerError> {
        let default_version = self
            .default_version
            .ok_or_else(|| LingerError::invalid_config("default_version is required"))?;
        if default_version.trim().is_empty() {
            return Err(LingerError::invalid_config(
                "default_version must not be empty",
            ));
        }
        Ok(UpdateSkillRequest { default_version })
    }
}

/// EN: Deletion result returned by `DELETE /v1/skills/{skill_id}`.
/// 中文：`DELETE /v1/skills/{skill_id}` 返回的删除结果。
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct SkillDeletion {
    /// EN: API object type, normally `skill.deleted`.
    /// 中文：API 对象类型，通常为 `skill.deleted`。
    pub object: String,
    /// EN: Whether the skill was deleted.
    /// 中文：skill 是否已删除。
    pub deleted: bool,
    /// EN: Deleted skill id.
    /// 中文：已删除的 skill ID。
    pub id: String,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl SkillDeletion {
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

/// EN: Incremental skill bundle content response.
/// 中文：增量 skill bundle 内容响应。
pub struct SkillContent {
    request_id: Option<RequestId>,
    body: BodyStream,
}

impl SkillContent {
    pub(crate) fn new(request_id: Option<RequestId>, body: BodyStream) -> Self {
        Self { request_id, body }
    }

    /// EN: Returns the OpenAI request id, when present.
    /// 中文：返回 OpenAI 请求 ID，如存在。
    pub fn request_id(&self) -> Option<&RequestId> {
        self.request_id.as_ref()
    }

    /// EN: Consumes this response and returns the incremental content stream.
    /// 中文：消耗此响应并返回增量内容流。
    pub fn into_stream(self) -> BodyStream {
        self.body
    }
}

/// EN: Immutable skill version metadata returned by the Skills API.
/// 中文：Skills API 返回的不可变 skill version 元数据。
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct SkillVersion {
    /// EN: API object type, normally `skill.version`.
    /// 中文：API 对象类型，通常为 `skill.version`。
    pub object: String,
    /// EN: Unique skill version identifier.
    /// 中文：唯一 skill version 标识符。
    pub id: String,
    /// EN: Parent skill identifier.
    /// 中文：父级 skill 标识符。
    pub skill_id: String,
    /// EN: Version number for this skill version.
    /// 中文：此 skill version 的版本号。
    pub version: String,
    /// EN: Unix timestamp for creation.
    /// 中文：创建时间的 Unix 时间戳。
    pub created_at: u64,
    /// EN: Skill version name.
    /// 中文：Skill version 名称。
    pub name: String,
    /// EN: Skill version description.
    /// 中文：Skill version 描述。
    pub description: String,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl SkillVersion {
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

/// EN: Page of skill versions returned by `GET /v1/skills/{skill_id}/versions`.
/// 中文：`GET /v1/skills/{skill_id}/versions` 返回的 skill version 分页。
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct SkillVersionPage {
    /// EN: API list object type.
    /// 中文：API 列表对象类型。
    pub object: String,
    /// EN: Skill versions on this page.
    /// 中文：本页 skill version。
    #[serde(default)]
    pub data: Vec<SkillVersion>,
    /// EN: First skill version id on this page.
    /// 中文：本页第一个 skill version ID。
    #[serde(default)]
    pub first_id: Option<String>,
    /// EN: Last skill version id on this page.
    /// 中文：本页最后一个 skill version ID。
    #[serde(default)]
    pub last_id: Option<String>,
    /// EN: Whether more skill versions are available.
    /// 中文：是否还有更多 skill version。
    pub has_more: bool,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl SkillVersionPage {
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

/// EN: Deletion result returned by `DELETE /v1/skills/{skill_id}/versions/{version}`.
/// 中文：`DELETE /v1/skills/{skill_id}/versions/{version}` 返回的删除结果。
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct SkillVersionDeletion {
    /// EN: API object type, normally `skill.version.deleted`.
    /// 中文：API 对象类型，通常为 `skill.version.deleted`。
    pub object: String,
    /// EN: Whether the skill version was deleted.
    /// 中文：skill version 是否已删除。
    pub deleted: bool,
    /// EN: Deleted skill version id.
    /// 中文：已删除的 skill version ID。
    pub id: String,
    /// EN: Deleted skill version number.
    /// 中文：已删除的 skill version 版本号。
    pub version: String,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl SkillVersionDeletion {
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
