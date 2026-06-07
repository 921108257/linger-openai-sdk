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
