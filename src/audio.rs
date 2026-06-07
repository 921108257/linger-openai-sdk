use crate::error::LingerError;
use crate::transport::{BodyStream, HttpRequest};
use crate::RequestId;
use bytes::Bytes;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// EN: Request body for `POST /v1/audio/speech`.
/// 中文：`POST /v1/audio/speech` 的请求体。
#[derive(Clone, Debug, Serialize, PartialEq)]
#[non_exhaustive]
pub struct CreateSpeechRequest {
    /// EN: Text-to-speech model id.
    /// 中文：文本转语音模型 ID。
    pub model: String,
    /// EN: Text input to synthesize.
    /// 中文：要合成的文本输入。
    pub input: String,
    /// EN: Voice used for synthesized audio.
    /// 中文：合成音频使用的声音。
    pub voice: String,
    /// EN: Optional audio response format.
    /// 中文：可选的音频响应格式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<String>,
    /// EN: Optional playback speed.
    /// 中文：可选的播放速度。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f32>,
    /// EN: Optional model instructions.
    /// 中文：可选的模型指令。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// EN: Forward-compatible optional fields not yet covered by handwritten types.
    /// 中文：手写类型尚未覆盖的前向兼容可选字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl CreateSpeechRequest {
    /// EN: Starts building a speech request.
    /// 中文：开始构建语音请求。
    pub fn builder() -> CreateSpeechRequestBuilder {
        CreateSpeechRequestBuilder::default()
    }
}

/// EN: Builder for speech requests.
/// 中文：语音请求的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateSpeechRequestBuilder {
    model: Option<String>,
    input: Option<String>,
    voice: Option<String>,
    response_format: Option<String>,
    speed: Option<f32>,
    instructions: Option<String>,
    extra: BTreeMap<String, Value>,
}

impl CreateSpeechRequestBuilder {
    /// EN: Sets the speech model id.
    /// 中文：设置语音模型 ID。
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// EN: Sets text input to synthesize.
    /// 中文：设置要合成的文本输入。
    pub fn input(mut self, input: impl Into<String>) -> Self {
        self.input = Some(input.into());
        self
    }

    /// EN: Sets the voice.
    /// 中文：设置声音。
    pub fn voice(mut self, voice: impl Into<String>) -> Self {
        self.voice = Some(voice.into());
        self
    }

    /// EN: Sets the optional audio response format.
    /// 中文：设置可选的音频响应格式。
    pub fn response_format(mut self, response_format: impl Into<String>) -> Self {
        self.response_format = Some(response_format.into());
        self
    }

    /// EN: Sets the optional playback speed.
    /// 中文：设置可选的播放速度。
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = Some(speed);
        self
    }

    /// EN: Sets optional model instructions.
    /// 中文：设置可选的模型指令。
    pub fn instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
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
    pub fn build(self) -> Result<CreateSpeechRequest, LingerError> {
        let model = required_string("model", self.model)?;
        let input = required_string("input", self.input)?;
        let voice = required_string("voice", self.voice)?;
        validate_optional_string("response_format", self.response_format.as_deref())?;
        validate_optional_string("instructions", self.instructions.as_deref())?;
        if self.speed.is_some_and(|speed| speed <= 0.0) {
            return Err(LingerError::invalid_config(
                "speed must be greater than zero",
            ));
        }
        Ok(CreateSpeechRequest {
            model,
            input,
            voice,
            response_format: self.response_format,
            speed: self.speed,
            instructions: self.instructions,
            extra: self.extra,
        })
    }
}

/// EN: Streaming speech audio response.
/// 中文：流式语音音频响应。
pub struct AudioSpeechResponse {
    request_id: Option<RequestId>,
    content_type: Option<String>,
    body: BodyStream,
}

impl AudioSpeechResponse {
    pub(crate) fn new(
        request_id: Option<RequestId>,
        content_type: Option<String>,
        body: BodyStream,
    ) -> Self {
        Self {
            request_id,
            content_type,
            body,
        }
    }

    /// EN: Returns the OpenAI request id, when present.
    /// 中文：返回 OpenAI 请求 ID，如存在。
    pub fn request_id(&self) -> Option<&RequestId> {
        self.request_id.as_ref()
    }

    /// EN: Returns the response content type, when present.
    /// 中文：返回响应内容类型，如存在。
    pub fn content_type(&self) -> Option<&str> {
        self.content_type.as_deref()
    }

    /// EN: Consumes this response and returns the incremental audio stream.
    /// 中文：消耗此响应并返回增量音频流。
    pub fn into_stream(self) -> BodyStream {
        self.body
    }
}

/// EN: Uploadable audio file bytes and multipart metadata.
/// 中文：可上传音频文件字节及 multipart 元数据。
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AudioUpload {
    /// EN: Filename sent in the multipart part.
    /// 中文：multipart 分段中发送的文件名。
    pub filename: String,
    /// EN: Content type sent for the audio part.
    /// 中文：音频分段发送的内容类型。
    pub content_type: String,
    content: Bytes,
}

impl AudioUpload {
    /// EN: Creates an upload from already available bytes without copying them.
    /// 中文：通过已可用字节创建上传对象，不复制这些字节。
    pub fn from_bytes(
        filename: impl Into<String>,
        content: impl Into<Bytes>,
    ) -> Result<Self, LingerError> {
        let filename = filename.into();
        validate_header_param("filename", &filename)?;
        Ok(Self {
            filename,
            content_type: "application/octet-stream".to_string(),
            content: content.into(),
        })
    }

    /// EN: Sets the audio part content type.
    /// 中文：设置音频分段的内容类型。
    pub fn content_type(mut self, content_type: impl Into<String>) -> Result<Self, LingerError> {
        let content_type = content_type.into();
        validate_header_value("content_type", &content_type)?;
        self.content_type = content_type;
        Ok(self)
    }
}

/// EN: Request body descriptor for `POST /v1/audio/transcriptions`.
/// 中文：`POST /v1/audio/transcriptions` 的请求体描述。
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreateTranscriptionRequest {
    /// EN: Audio file to transcribe.
    /// 中文：要转写的音频文件。
    pub file: AudioUpload,
    /// EN: Transcription model id.
    /// 中文：转写模型 ID。
    pub model: String,
    /// EN: Optional input language.
    /// 中文：可选的输入语言。
    pub language: Option<String>,
    /// EN: Optional prompt.
    /// 中文：可选提示。
    pub prompt: Option<String>,
    /// EN: Optional response format.
    /// 中文：可选响应格式。
    pub response_format: Option<String>,
    /// EN: Optional sampling temperature.
    /// 中文：可选采样温度。
    pub temperature: Option<f32>,
}

impl CreateTranscriptionRequest {
    /// EN: Starts building a transcription request.
    /// 中文：开始构建转写请求。
    pub fn builder() -> CreateTranscriptionRequestBuilder {
        CreateTranscriptionRequestBuilder::default()
    }

    pub(crate) fn apply_multipart_body(&self, request: &mut HttpRequest) {
        let mut fields = Vec::new();
        fields.push(("model".to_string(), self.model.clone()));
        push_optional_field(&mut fields, "language", self.language.as_deref());
        push_optional_field(&mut fields, "prompt", self.prompt.as_deref());
        push_optional_field(
            &mut fields,
            "response_format",
            self.response_format.as_deref(),
        );
        if let Some(temperature) = self.temperature {
            fields.push(("temperature".to_string(), temperature.to_string()));
        }
        apply_audio_multipart(request, &self.file, fields);
    }
}

/// EN: Builder for transcription requests.
/// 中文：转写请求的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateTranscriptionRequestBuilder {
    file: Option<AudioUpload>,
    model: Option<String>,
    language: Option<String>,
    prompt: Option<String>,
    response_format: Option<String>,
    temperature: Option<f32>,
}

impl CreateTranscriptionRequestBuilder {
    /// EN: Sets the audio file.
    /// 中文：设置音频文件。
    pub fn file(mut self, file: AudioUpload) -> Self {
        self.file = Some(file);
        self
    }

    /// EN: Sets the transcription model id.
    /// 中文：设置转写模型 ID。
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// EN: Sets the optional language.
    /// 中文：设置可选语言。
    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// EN: Sets the optional prompt.
    /// 中文：设置可选提示。
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    /// EN: Sets the optional response format.
    /// 中文：设置可选响应格式。
    pub fn response_format(mut self, response_format: impl Into<String>) -> Self {
        self.response_format = Some(response_format.into());
        self
    }

    /// EN: Sets the optional temperature.
    /// 中文：设置可选 temperature。
    pub fn temperature(mut self, temperature: f32) -> Self {
        self.temperature = Some(temperature);
        self
    }

    /// EN: Builds and validates the request.
    /// 中文：构建并校验请求。
    pub fn build(self) -> Result<CreateTranscriptionRequest, LingerError> {
        let file = self
            .file
            .ok_or_else(|| LingerError::invalid_config("file is required"))?;
        let model = required_string("model", self.model)?;
        validate_optional_string("language", self.language.as_deref())?;
        validate_optional_string("prompt", self.prompt.as_deref())?;
        validate_optional_string("response_format", self.response_format.as_deref())?;
        Ok(CreateTranscriptionRequest {
            file,
            model,
            language: self.language,
            prompt: self.prompt,
            response_format: self.response_format,
            temperature: self.temperature,
        })
    }
}

/// EN: Request body descriptor for `POST /v1/audio/translations`.
/// 中文：`POST /v1/audio/translations` 的请求体描述。
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreateTranslationRequest {
    /// EN: Audio file to translate.
    /// 中文：要翻译的音频文件。
    pub file: AudioUpload,
    /// EN: Translation model id.
    /// 中文：翻译模型 ID。
    pub model: String,
    /// EN: Optional prompt.
    /// 中文：可选提示。
    pub prompt: Option<String>,
    /// EN: Optional response format.
    /// 中文：可选响应格式。
    pub response_format: Option<String>,
    /// EN: Optional sampling temperature.
    /// 中文：可选采样温度。
    pub temperature: Option<f32>,
}

impl CreateTranslationRequest {
    /// EN: Starts building a translation request.
    /// 中文：开始构建翻译请求。
    pub fn builder() -> CreateTranslationRequestBuilder {
        CreateTranslationRequestBuilder::default()
    }

    pub(crate) fn apply_multipart_body(&self, request: &mut HttpRequest) {
        let mut fields = Vec::new();
        fields.push(("model".to_string(), self.model.clone()));
        push_optional_field(&mut fields, "prompt", self.prompt.as_deref());
        push_optional_field(
            &mut fields,
            "response_format",
            self.response_format.as_deref(),
        );
        if let Some(temperature) = self.temperature {
            fields.push(("temperature".to_string(), temperature.to_string()));
        }
        apply_audio_multipart(request, &self.file, fields);
    }
}

/// EN: Builder for translation requests.
/// 中文：翻译请求的构建器。
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreateTranslationRequestBuilder {
    file: Option<AudioUpload>,
    model: Option<String>,
    prompt: Option<String>,
    response_format: Option<String>,
    temperature: Option<f32>,
}

impl CreateTranslationRequestBuilder {
    /// EN: Sets the audio file.
    /// 中文：设置音频文件。
    pub fn file(mut self, file: AudioUpload) -> Self {
        self.file = Some(file);
        self
    }

    /// EN: Sets the translation model id.
    /// 中文：设置翻译模型 ID。
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// EN: Sets the optional prompt.
    /// 中文：设置可选提示。
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    /// EN: Sets the optional response format.
    /// 中文：设置可选响应格式。
    pub fn response_format(mut self, response_format: impl Into<String>) -> Self {
        self.response_format = Some(response_format.into());
        self
    }

    /// EN: Sets the optional temperature.
    /// 中文：设置可选 temperature。
    pub fn temperature(mut self, temperature: f32) -> Self {
        self.temperature = Some(temperature);
        self
    }

    /// EN: Builds and validates the request.
    /// 中文：构建并校验请求。
    pub fn build(self) -> Result<CreateTranslationRequest, LingerError> {
        let file = self
            .file
            .ok_or_else(|| LingerError::invalid_config("file is required"))?;
        let model = required_string("model", self.model)?;
        validate_optional_string("prompt", self.prompt.as_deref())?;
        validate_optional_string("response_format", self.response_format.as_deref())?;
        Ok(CreateTranslationRequest {
            file,
            model,
            prompt: self.prompt,
            response_format: self.response_format,
            temperature: self.temperature,
        })
    }
}

/// EN: JSON transcription response.
/// 中文：JSON 转写响应。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[non_exhaustive]
pub struct AudioTranscription {
    /// EN: Transcribed text.
    /// 中文：转写文本。
    pub text: String,
    /// EN: Additional fields preserved for forward compatibility.
    /// 中文：为前向兼容保留的额外字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl AudioTranscription {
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

/// EN: JSON translation response.
/// 中文：JSON 翻译响应。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[non_exhaustive]
pub struct AudioTranslation {
    /// EN: Translated text.
    /// 中文：翻译文本。
    pub text: String,
    /// EN: Additional fields preserved for forward compatibility.
    /// 中文：为前向兼容保留的额外字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
    /// EN: OpenAI request id from response headers.
    /// 中文：响应头中的 OpenAI 请求 ID。
    #[serde(skip)]
    request_id: Option<RequestId>,
}

impl AudioTranslation {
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

fn apply_audio_multipart(
    request: &mut HttpRequest,
    file: &AudioUpload,
    fields: Vec<(String, String)>,
) {
    let boundary = multipart_boundary(&file.content);
    request.insert_header(
        "content-type",
        format!("multipart/form-data; boundary={boundary}"),
    );
    let mut chunks = Vec::new();
    for (name, value) in fields {
        chunks.push(Ok(Bytes::from(format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
        ))));
    }
    chunks.push(Ok(Bytes::from(format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{}\"\r\nContent-Type: {}\r\n\r\n",
        escape_multipart_param(&file.filename),
        file.content_type
    ))));
    chunks.push(Ok(file.content.clone()));
    chunks.push(Ok(Bytes::from(format!("\r\n--{boundary}--\r\n"))));
    request.set_body_stream(futures_util::stream::iter(chunks));
}

fn push_optional_field(fields: &mut Vec<(String, String)>, name: &str, value: Option<&str>) {
    if let Some(value) = value {
        fields.push((name.to_string(), value.to_string()));
    }
}

fn multipart_boundary(content: &Bytes) -> String {
    for counter in 0.. {
        let boundary = format!("linger-openai-sdk-audio-boundary-{counter}");
        if !contains_bytes(content, boundary.as_bytes()) {
            return boundary;
        }
    }
    unreachable!("unbounded boundary counter")
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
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

fn validate_header_param(name: &str, value: &str) -> Result<(), LingerError> {
    if value.trim().is_empty() {
        return Err(LingerError::invalid_config(format!("{name} is required")));
    }
    validate_header_value(name, value)
}

fn validate_header_value(name: &str, value: &str) -> Result<(), LingerError> {
    if value.contains('\r') || value.contains('\n') {
        return Err(LingerError::invalid_config(format!(
            "{name} must not contain CR or LF"
        )));
    }
    Ok(())
}

fn escape_multipart_param(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}
