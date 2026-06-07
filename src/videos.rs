use crate::transport::BodyStream;
use crate::LingerError;
use crate::RequestId;
use serde::{Deserialize, Serialize};

/// EN: Video job metadata returned by the Videos API.
/// 中文：Videos API 返回的视频任务元数据。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct Video {
    /// EN: Unique video job identifier.
    /// 中文：唯一的视频任务标识符。
    pub id: String,
    /// EN: API object type, normally `video`.
    /// 中文：API 对象类型，通常为 `video`。
    pub object: String,
    /// EN: Video generation model that produced the job.
    /// 中文：生成该任务的视频模型。
    pub model: String,
    /// EN: Current lifecycle status for the video job.
    /// 中文：视频任务当前生命周期状态。
    pub status: String,
    /// EN: Approximate completion percentage.
    /// 中文：近似完成百分比。
    pub progress: u32,
    /// EN: Unix timestamp for when the job was created.
    /// 中文：任务创建时间的 Unix 时间戳。
    pub created_at: u64,
    /// EN: Unix timestamp for completion, when finished.
    /// 中文：任务完成时间的 Unix 时间戳，如已完成。
    pub completed_at: Option<u64>,
    /// EN: Unix timestamp for downloadable asset expiration, when set.
    /// 中文：可下载资产过期时间的 Unix 时间戳，如已设置。
    pub expires_at: Option<u64>,
    /// EN: Prompt used to generate the video, when available.
    /// 中文：用于生成视频的提示词，如可用。
    pub prompt: Option<String>,
    /// EN: Resolution of the generated video.
    /// 中文：生成视频的分辨率。
    pub size: String,
    /// EN: Duration of the generated clip in seconds.
    /// 中文：生成片段的秒数。
    pub seconds: String,
    /// EN: Source video id when this video is a remix.
    /// 中文：当该视频为 remix 时的源视频 ID。
    pub remixed_from_video_id: Option<String>,
    /// EN: Error payload when video generation failed.
    /// 中文：视频生成失败时的错误载荷。
    pub error: Option<VideoError>,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl Video {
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

/// EN: Page of videos returned by `GET /v1/videos`.
/// 中文：`GET /v1/videos` 返回的视频分页。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct VideoPage {
    /// EN: API list object type.
    /// 中文：API 列表对象类型。
    pub object: String,
    /// EN: Videos on this page.
    /// 中文：本页视频。
    #[serde(default)]
    pub data: Vec<Video>,
    /// EN: First video id on this page.
    /// 中文：本页第一个视频 ID。
    pub first_id: Option<String>,
    /// EN: Last video id on this page.
    /// 中文：本页最后一个视频 ID。
    pub last_id: Option<String>,
    /// EN: Whether more videos are available.
    /// 中文：是否还有更多视频。
    pub has_more: bool,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl VideoPage {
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

/// EN: JSON request body for `POST /v1/videos`.
/// 中文：`POST /v1/videos` 的 JSON 请求体。
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct CreateVideoRequest {
    /// EN: Text prompt that describes the video to generate.
    /// 中文：描述要生成视频的文本提示词。
    pub prompt: String,
    /// EN: Optional video generation model.
    /// 中文：可选的视频生成模型。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// EN: Optional reference object that guides generation.
    /// 中文：可选的参考对象，用于引导生成。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_reference: Option<serde_json::Value>,
    /// EN: Optional clip duration in seconds as a documented string value.
    /// 中文：可选的视频秒数，使用文档中的字符串值。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<String>,
    /// EN: Optional output resolution.
    /// 中文：可选的输出分辨率。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
}

impl CreateVideoRequest {
    /// EN: Returns a builder for video creation requests.
    /// 中文：返回 video 创建请求的构建器。
    pub fn builder() -> CreateVideoRequestBuilder {
        CreateVideoRequestBuilder::default()
    }
}

/// EN: Builder for `CreateVideoRequest`.
/// 中文：`CreateVideoRequest` 的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateVideoRequestBuilder {
    prompt: Option<String>,
    model: Option<String>,
    input_reference: Option<serde_json::Value>,
    seconds: Option<String>,
    size: Option<String>,
}

impl CreateVideoRequestBuilder {
    /// EN: Sets the prompt for video generation.
    /// 中文：设置视频生成提示词。
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    /// EN: Sets the optional video generation model.
    /// 中文：设置可选的视频生成模型。
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// EN: Sets an optional reference object that guides generation.
    /// 中文：设置可选的参考对象，用于引导生成。
    pub fn input_reference(mut self, input_reference: serde_json::Value) -> Self {
        self.input_reference = Some(input_reference);
        self
    }

    /// EN: Sets the optional clip duration in seconds.
    /// 中文：设置可选的视频秒数。
    pub fn seconds(mut self, seconds: impl Into<String>) -> Self {
        self.seconds = Some(seconds.into());
        self
    }

    /// EN: Sets the optional output resolution.
    /// 中文：设置可选的输出分辨率。
    pub fn size(mut self, size: impl Into<String>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// EN: Builds a validated video creation request.
    /// 中文：构建经过校验的视频创建请求。
    pub fn build(self) -> Result<CreateVideoRequest, LingerError> {
        let prompt = self
            .prompt
            .ok_or_else(|| LingerError::invalid_config("prompt is required"))?;
        if prompt.trim().is_empty() {
            return Err(LingerError::invalid_config("prompt must not be empty"));
        }
        Ok(CreateVideoRequest {
            prompt,
            model: self.model,
            input_reference: self.input_reference,
            seconds: self.seconds,
            size: self.size,
        })
    }
}

/// EN: Reference to a completed video used by JSON video APIs.
/// 中文：JSON video API 使用的已完成视频引用。
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct VideoReferenceInput {
    /// EN: Completed video identifier.
    /// 中文：已完成视频的标识符。
    pub id: String,
}

impl VideoReferenceInput {
    /// EN: Creates a validated video reference from an id.
    /// 中文：根据 ID 创建经过校验的视频引用。
    pub fn new(id: impl Into<String>) -> Result<Self, LingerError> {
        let id = id.into();
        let id = id.trim();
        if id.is_empty() {
            return Err(LingerError::invalid_config("video id is required"));
        }
        Ok(Self { id: id.to_owned() })
    }
}

/// EN: JSON request body for `POST /v1/videos/edits`.
/// 中文：`POST /v1/videos/edits` 的 JSON 请求体。
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct CreateVideoEditRequest {
    /// EN: Completed video to edit.
    /// 中文：要编辑的已完成视频。
    pub video: VideoReferenceInput,
    /// EN: Text prompt describing how to edit the source video.
    /// 中文：描述如何编辑源视频的文本提示词。
    pub prompt: String,
}

impl CreateVideoEditRequest {
    /// EN: Returns a builder for video edit requests.
    /// 中文：返回 video edit 请求的构建器。
    pub fn builder() -> CreateVideoEditRequestBuilder {
        CreateVideoEditRequestBuilder::default()
    }
}

/// EN: Builder for `CreateVideoEditRequest`.
/// 中文：`CreateVideoEditRequest` 的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateVideoEditRequestBuilder {
    video: Option<VideoReferenceInput>,
    prompt: Option<String>,
}

impl CreateVideoEditRequestBuilder {
    /// EN: Sets the completed video id to edit.
    /// 中文：设置要编辑的已完成视频 ID。
    pub fn video_id(mut self, video_id: impl Into<String>) -> Self {
        self.video = VideoReferenceInput::new(video_id).ok();
        self
    }

    /// EN: Sets the prompt describing how to edit the source video.
    /// 中文：设置描述如何编辑源视频的提示词。
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    /// EN: Builds a validated video edit request.
    /// 中文：构建经过校验的视频编辑请求。
    pub fn build(self) -> Result<CreateVideoEditRequest, LingerError> {
        let video = self
            .video
            .ok_or_else(|| LingerError::invalid_config("video id is required"))?;
        let prompt = self
            .prompt
            .ok_or_else(|| LingerError::invalid_config("prompt is required"))?;
        if prompt.trim().is_empty() {
            return Err(LingerError::invalid_config("prompt must not be empty"));
        }
        Ok(CreateVideoEditRequest { video, prompt })
    }
}

/// EN: JSON request body for `POST /v1/videos/extensions`.
/// 中文：`POST /v1/videos/extensions` 的 JSON 请求体。
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct CreateVideoExtensionRequest {
    /// EN: Completed video to extend.
    /// 中文：要扩展的已完成视频。
    pub video: VideoReferenceInput,
    /// EN: Updated prompt that directs the extension generation.
    /// 中文：用于指导扩展生成的更新提示词。
    pub prompt: String,
    /// EN: Length of the newly generated extension segment in seconds.
    /// 中文：新生成扩展片段的秒数。
    pub seconds: String,
}

impl CreateVideoExtensionRequest {
    /// EN: Returns a builder for video extension requests.
    /// 中文：返回 video extension 请求的构建器。
    pub fn builder() -> CreateVideoExtensionRequestBuilder {
        CreateVideoExtensionRequestBuilder::default()
    }
}

/// EN: Builder for `CreateVideoExtensionRequest`.
/// 中文：`CreateVideoExtensionRequest` 的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateVideoExtensionRequestBuilder {
    video: Option<VideoReferenceInput>,
    prompt: Option<String>,
    seconds: Option<String>,
}

impl CreateVideoExtensionRequestBuilder {
    /// EN: Sets the completed video id to extend.
    /// 中文：设置要扩展的已完成视频 ID。
    pub fn video_id(mut self, video_id: impl Into<String>) -> Self {
        self.video = VideoReferenceInput::new(video_id).ok();
        self
    }

    /// EN: Sets the prompt that directs the extension generation.
    /// 中文：设置指导扩展生成的提示词。
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    /// EN: Sets the extension duration in seconds.
    /// 中文：设置扩展片段的秒数。
    pub fn seconds(mut self, seconds: impl Into<String>) -> Self {
        self.seconds = Some(seconds.into());
        self
    }

    /// EN: Builds a validated video extension request.
    /// 中文：构建经过校验的视频扩展请求。
    pub fn build(self) -> Result<CreateVideoExtensionRequest, LingerError> {
        let video = self
            .video
            .ok_or_else(|| LingerError::invalid_config("video id is required"))?;
        let prompt = self
            .prompt
            .ok_or_else(|| LingerError::invalid_config("prompt is required"))?;
        if prompt.trim().is_empty() {
            return Err(LingerError::invalid_config("prompt must not be empty"));
        }
        let seconds = self
            .seconds
            .ok_or_else(|| LingerError::invalid_config("seconds is required"))?;
        if seconds.trim().is_empty() {
            return Err(LingerError::invalid_config("seconds must not be empty"));
        }
        Ok(CreateVideoExtensionRequest {
            video,
            prompt,
            seconds,
        })
    }
}

/// EN: Request body for `POST /v1/videos/{video_id}/remix`.
/// 中文：`POST /v1/videos/{video_id}/remix` 的请求体。
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct CreateVideoRemixRequest {
    /// EN: Updated prompt that directs the remix generation.
    /// 中文：用于指导 remix 生成的更新提示词。
    pub prompt: String,
}

impl CreateVideoRemixRequest {
    /// EN: Returns a builder for video remix requests.
    /// 中文：返回 video remix 请求构建器。
    pub fn builder() -> CreateVideoRemixRequestBuilder {
        CreateVideoRemixRequestBuilder::default()
    }
}

/// EN: Builder for `CreateVideoRemixRequest`.
/// 中文：`CreateVideoRemixRequest` 的构建器。
#[derive(Clone, Debug, Default)]
pub struct CreateVideoRemixRequestBuilder {
    prompt: Option<String>,
}

impl CreateVideoRemixRequestBuilder {
    /// EN: Sets the updated prompt for the remix.
    /// 中文：设置 remix 的更新提示词。
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    /// EN: Builds a validated video remix request.
    /// 中文：构建经过校验的 video remix 请求。
    pub fn build(self) -> Result<CreateVideoRemixRequest, LingerError> {
        let prompt = self
            .prompt
            .ok_or_else(|| LingerError::invalid_config("prompt is required"))?;
        if prompt.trim().is_empty() {
            return Err(LingerError::invalid_config("prompt must not be empty"));
        }
        Ok(CreateVideoRemixRequest { prompt })
    }
}

/// EN: Video character metadata returned by the Videos API.
/// 中文：Videos API 返回的视频角色元数据。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct VideoCharacter {
    /// EN: Character identifier, when available.
    /// 中文：角色标识符，如可用。
    pub id: Option<String>,
    /// EN: Character display name, when available.
    /// 中文：角色显示名称，如可用。
    pub name: Option<String>,
    /// EN: Unix timestamp for when the character was created.
    /// 中文：角色创建时间的 Unix 时间戳。
    pub created_at: u64,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl VideoCharacter {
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

/// EN: Error payload embedded in failed video jobs.
/// 中文：失败视频任务中嵌入的错误载荷。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct VideoError {
    /// EN: Machine-readable error code.
    /// 中文：机器可读的错误代码。
    pub code: String,
    /// EN: Human-readable error message.
    /// 中文：人类可读的错误消息。
    pub message: String,
}

/// EN: Deletion result returned by `DELETE /v1/videos/{video_id}`.
/// 中文：`DELETE /v1/videos/{video_id}` 返回的删除结果。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct VideoDeletion {
    /// EN: API object type, normally `video.deleted`.
    /// 中文：API 对象类型，通常为 `video.deleted`。
    pub object: String,
    /// EN: Whether the video was deleted.
    /// 中文：视频是否已删除。
    pub deleted: bool,
    /// EN: Deleted video id.
    /// 中文：已删除的视频 ID。
    pub id: String,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl VideoDeletion {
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

/// EN: Incremental video content response.
/// 中文：增量视频内容响应。
pub struct VideoContent {
    request_id: Option<RequestId>,
    body: BodyStream,
}

impl VideoContent {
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

/// EN: Downloadable video content variant.
/// 中文：可下载的视频内容变体。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VideoContentVariant {
    /// EN: Rendered MP4 video.
    /// 中文：渲染后的 MP4 视频。
    Video,
    /// EN: Thumbnail preview image.
    /// 中文：缩略图预览图片。
    Thumbnail,
    /// EN: Spritesheet preview image.
    /// 中文：精灵图预览图片。
    Spritesheet,
}

impl VideoContentVariant {
    pub(crate) fn as_query_value(self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::Thumbnail => "thumbnail",
            Self::Spritesheet => "spritesheet",
        }
    }
}
