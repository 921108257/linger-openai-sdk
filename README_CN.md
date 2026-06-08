# linger-openai-sdk 使用说明

`linger-openai-sdk` 是一个 Rust 原生的 OpenAI API SDK。它面向当前 OpenAI 官方 API 的主要用户侧功能，实现了请求构建、类型化响应、流式事件、文件/多段上传、结构化错误、重试配置、超时错误分类、诊断脱敏和可替换传输层。

当前重点覆盖主 API 功能，不包含 Organization/Admin/Projects 管理类 API。Node SDK 中已经弃用的旧方法也不是本 SDK 的实现重点。

## 目录

- [安装](#安装)
- [快速开始](#快速开始)
- [客户端配置](#客户端配置)
- [错误处理](#错误处理)
- [Responses API](#responses-api)
- [Chat Completions](#chat-completions)
- [Completions](#completions)
- [Embeddings](#embeddings)
- [Moderations](#moderations)
- [Models](#models)
- [Files 和 Uploads](#files-和-uploads)
- [Images](#images)
- [Audio](#audio)
- [Videos](#videos)
- [Realtime](#realtime)
- [Vector Stores](#vector-stores)
- [Conversations](#conversations)
- [Assistants 和 Threads](#assistants-和-threads)
- [Batches](#batches)
- [Fine-tuning](#fine-tuning)
- [Evals](#evals)
- [Containers](#containers)
- [Skills](#skills)
- [ChatKit](#chatkit)
- [Webhooks](#webhooks)
- [重试和传输层](#重试和传输层)
- [当前范围限制](#当前范围限制)

## 安装

本仓库当前是本地 crate，可以通过 path 依赖使用：

```toml
[dependencies]
linger-openai-sdk = { path = "../linger-openai-sdk" }
```

默认 feature 会启用 `reqwest` 传输层和 `rustls`：

```toml
[dependencies]
linger-openai-sdk = { path = "../linger-openai-sdk", features = ["reqwest-transport", "rustls-tls"] }
```

如果你要禁用默认传输层并自己提供 `Transport`：

```toml
[dependencies]
linger-openai-sdk = { path = "../linger-openai-sdk", default-features = false }
```

最低 Rust 版本：`1.82`。

## 快速开始

```rust
use linger_openai_sdk::{Client, CreateResponseRequest, LingerError};

async fn run() -> Result<(), LingerError> {
    let api_key = std::env::var("OPENAI_API_KEY")
        .map_err(|_| LingerError::invalid_config("OPENAI_API_KEY is required"))?;

    let client = Client::new(api_key)?;
    let response = client
        .responses()
        .create(
            CreateResponseRequest::builder()
                .model("gpt-5.1")
                .input("用一句话介绍 Rust。")
                .build()?,
        )
        .await?;

    println!("{}", response.output_text());
    Ok(())
}
```

本 SDK 暴露的是 async API。默认传输层使用 `reqwest`，但 SDK core 不把 public API 锁死到某个 async runtime。

## 客户端配置

最简单方式：

```rust
use linger_openai_sdk::Client;

let client = Client::new("sk-...")?;
```

使用 `ClientConfig` 配置 organization、project、base URL 和重试策略。当前自定义配置需要显式传入传输层：

```rust
use linger_openai_sdk::{
    transport::ReqwestTransport,
    Client, ClientConfig, RetryPolicy, SharedTransport,
};

let config = ClientConfig::builder()
    .api_key("sk-...")
    .organization("org_...")
    .project("proj_...")
    .base_url("https://api.openai.com")
    .retry_policy(RetryPolicy::default())
    .build()?;

let client =
    Client::with_config_and_transport(config, SharedTransport::new(ReqwestTransport::default()));
```

如果要接入自定义 HTTP 客户端，使用：

```rust
use linger_openai_sdk::{Client, ClientConfig, SharedTransport};

let client = Client::with_config_and_transport(config, transport);
```

自定义传输层需要实现 `Transport` trait。
如果要配置底层连接、请求或读取超时，可以用自定义 `reqwest::Client` 创建 `ReqwestTransport::new(client)`，再通过 `with_config_and_transport` 注入。

## 错误处理

所有 SDK 方法返回 `Result<T, LingerError>`。错误是结构化的，不会被压平成字符串。

```rust
use linger_openai_sdk::{ErrorKind, LingerError};

fn inspect_error(error: LingerError) {
    match error.kind() {
        ErrorKind::Api(api) => {
            eprintln!("status: {}", api.status);
            eprintln!("request id: {:?}", api.request_id);
            eprintln!("message: {}", api.error.message);
            eprintln!("type: {:?}", api.error.r#type);
            eprintln!("code: {:?}", api.error.code);
            eprintln!("param: {:?}", api.error.param);
        }
        ErrorKind::Timeout { .. } => eprintln!("request timed out"),
        ErrorKind::Transport { .. } => eprintln!("transport failed"),
        ErrorKind::Serialization { .. } => eprintln!("serialization/deserialization failed"),
        ErrorKind::Streaming { .. } => eprintln!("streaming failed"),
        ErrorKind::RetryExhausted(details) => {
            eprintln!("attempts: {}", details.attempts);
            eprintln!("last error: {:?}", details.last_error);
        }
        ErrorKind::InvalidConfig { .. } => eprintln!("invalid SDK configuration"),
        _ => eprintln!("other SDK error"),
    }
}
```

SDK 会保留有用诊断字段，例如 HTTP status、request id、响应头、OpenAI error type/code/param/message。敏感 header 和 secret 在 Debug/诊断路径中会脱敏。

## Responses API

Responses 是当前主力生成 API。支持创建、检索、取消、删除、输入项列表、输入 token 计数、上下文压缩和 SSE 流式响应。

### 创建响应

```rust
use linger_openai_sdk::{Client, CreateResponseRequest};

let response = client
    .responses()
    .create(
        CreateResponseRequest::builder()
            .model("gpt-5.1")
            .input("写一个三行的发布公告。")
            .instructions("保持简洁。")
            .build()?,
    )
    .await?;

println!("{}", response.output_text());
```

### 常用参数

```rust
use linger_openai_sdk::{
    CreateResponseRequest, ResponseReasoning, ResponseReasoningEffort,
    ResponseTextConfig, ResponseTextVerbosity,
};

let request = CreateResponseRequest::builder()
    .model("gpt-5.1")
    .input("分析这段日志的异常原因。")
    .reasoning(
        ResponseReasoning::builder()
            .effort(ResponseReasoningEffort::Medium)
            .build()
    )
    .text(
        ResponseTextConfig::builder()
            .verbosity(ResponseTextVerbosity::Low)
            .build()
    )
    .temperature(0.2)?
    .max_output_tokens(800)?
    .build()?;
```

### 工具配置

Responses 支持函数工具、文件搜索、web search、code interpreter、image generation、MCP、computer、shell、local shell、apply patch、custom、namespace、tool search 等工具类型。

```rust
use linger_openai_sdk::{
    CreateResponseRequest, ResponseFunctionTool, ResponseToolChoice,
};

let weather_tool = ResponseFunctionTool::builder("get_weather")
    .description("Get current weather for a city")
    .parameters(serde_json::json!({
        "type": "object",
        "properties": {
            "city": { "type": "string" }
        },
        "required": ["city"],
        "additionalProperties": false
    }))
    .build()?;

let request = CreateResponseRequest::builder()
    .model("gpt-5.1")
    .input("北京今天适合跑步吗？")
    .tools([weather_tool])
    .tool_choice(ResponseToolChoice::Auto)
    .build()?;
```

### 流式响应

```rust
use futures_util::StreamExt;
use linger_openai_sdk::{CreateResponseRequest, ResponseStreamEvent};

let mut stream = client
    .responses()
    .create_stream(
        CreateResponseRequest::builder()
            .model("gpt-5.1")
            .input("逐步输出一个短故事。")
            .build()?,
    )
    .await?;

while let Some(item) = stream.next().await {
    let item = item?;
    if let Some(delta) = item.output_text_delta() {
        print!("{delta}");
    }

    if let ResponseStreamEvent::Completed { response } = item.event {
        eprintln!("completed: {}", response.id);
    }
}
```

流式事件是增量解析的，不会先把完整 SSE 响应缓存在内存中。

### 其它 Responses 方法

```rust
let response = client.responses().retrieve("resp_123").await?;
let cancelled = client.responses().cancel("resp_123").await?;
let deleted = client.responses().delete("resp_123").await?;
let input_items = client.responses().list_input_items("resp_123").await?;
```

输入 token 计数：

```rust
use linger_openai_sdk::CreateResponseInputTokensRequest;

let tokens = client
    .responses()
    .input_tokens()
    .count(
        CreateResponseInputTokensRequest::builder()
            .model("gpt-5.1")
            .input("需要计数的文本")
            .build()?,
    )
    .await?;
```

上下文压缩：

```rust
use linger_openai_sdk::CompactResponseRequest;

let compacted = client
    .responses()
    .compact(
        CompactResponseRequest::builder()
            .model("gpt-5.1")
            .input("长对话上下文")
            .build()?,
    )
    .await?;
```

## Chat Completions

```rust
use linger_openai_sdk::{ChatMessage, CreateChatCompletionRequest};

let completion = client
    .chat()
    .completions()
    .create(
        CreateChatCompletionRequest::builder()
            .model("gpt-4.1")
            .message(ChatMessage::system("你是一个简洁的助手。"))
            .message(ChatMessage::user("给我一个 Rust async 的例子。"))
            .build()?,
    )
    .await?;

if let Some(choice) = completion.choices.first() {
    println!("{:?}", choice.message.content);
}
```

已实现的 stored chat completions 方法：

```rust
let page = client.chat().completions().list().await?;
let item = client.chat().completions().retrieve("chatcmpl_123").await?;
let updated = client.chat().completions().modify("chatcmpl_123", request).await?;
let deleted = client.chat().completions().delete("chatcmpl_123").await?;
let messages = client.chat().completions().messages().list("chatcmpl_123").await?;
```

## Completions

```rust
use linger_openai_sdk::{CompletionPrompt, CreateCompletionRequest};

let completion = client
    .completions()
    .create(
        CreateCompletionRequest::builder()
            .model("gpt-3.5-turbo-instruct")
            .prompt(CompletionPrompt::Text("Complete this sentence: Rust is"))
            .max_tokens(64)
            .build()?,
    )
    .await?;
```

流式 completions：

```rust
use futures_util::StreamExt;

let mut stream = client
    .completions()
    .create_stream(
        CreateCompletionRequest::builder()
            .model("gpt-3.5-turbo-instruct")
            .prompt(CompletionPrompt::Text("Once upon a time"))
            .stream(true)
            .build()?,
    )
    .await?;

while let Some(item) = stream.next().await {
    let item = item?;
    println!("{:?}", item);
}
```

## Embeddings

```rust
use linger_openai_sdk::{CreateEmbeddingRequest, EmbeddingInput};

let response = client
    .embeddings()
    .create(
        CreateEmbeddingRequest::builder()
            .model("text-embedding-3-small")
            .input(EmbeddingInput::String("要向量化的文本".to_string()))
            .build()?,
    )
    .await?;

println!("dimensions: {}", response.data[0].embedding.len());
```

## Moderations

```rust
use linger_openai_sdk::{CreateModerationRequest, ModerationInput};

let result = client
    .moderations()
    .create(
        CreateModerationRequest::builder()
            .model("omni-moderation-latest")
            .input(ModerationInput::Text("需要审核的内容".to_string()))
            .build()?,
    )
    .await?;
```

## Models

```rust
let models = client.models().list().await?;
let model = client.models().retrieve("gpt-5.1").await?;
let deleted = client.models().delete("ft:gpt-...").await?;
```

## Files 和 Uploads

### Files

```rust
use bytes::Bytes;
use linger_openai_sdk::{CreateFileRequest, FileUpload};

let file = FileUpload::from_bytes("data.jsonl", Bytes::from_static(b"{\"prompt\":\"x\"}\n"))?;

let uploaded = client
    .files()
    .create(
        CreateFileRequest::builder()
            .file(file)
            .purpose("fine-tune")
            .build()?,
    )
    .await?;
```

其它文件操作：

```rust
let files = client.files().list().await?;
let file = client.files().retrieve("file-abc123").await?;
let content = client.files().content("file-abc123").await?;
let deleted = client.files().delete("file-abc123").await?;
```

下载内容是增量流：

```rust
use futures_util::TryStreamExt;

let content = client.files().content("file-abc123").await?;
let bytes = content.into_stream().try_concat().await?;
```

### Uploads

适合大文件分段上传：

```rust
use bytes::Bytes;
use linger_openai_sdk::{
    CompleteUploadRequest, CreateUploadPartRequest, CreateUploadRequest, UploadPartData,
};

let upload = client
    .uploads()
    .create(
        CreateUploadRequest::builder()
            .filename("big.jsonl")
            .purpose("fine-tune")
            .bytes(1024)
            .mime_type("application/jsonl")
            .build()?,
    )
    .await?;

let part = client
    .uploads()
    .parts(&upload.id)
    .create(
        CreateUploadPartRequest::builder()
            .data(UploadPartData::from_bytes("part-1", Bytes::from_static(b"..."))?)
            .build()?,
    )
    .await?;

let completed = client
    .uploads()
    .complete(
        &upload.id,
        CompleteUploadRequest::builder()
            .part_id(part.id)
            .build()?,
    )
    .await?;
```

也可以取消：

```rust
let cancelled = client.uploads().cancel("upload_abc123").await?;
```

## Images

### 生成图像

```rust
use linger_openai_sdk::CreateImageRequest;

let images = client
    .images()
    .generate(
        CreateImageRequest::builder()
            .model("gpt-image-1")
            .prompt("一张极简风格的 Rust 标志插画")
            .size("1024x1024")
            .build()?,
    )
    .await?;
```

### 编辑和变体

```rust
use bytes::Bytes;
use linger_openai_sdk::{CreateImageVariationRequest, ImageUpload};

let image = ImageUpload::from_bytes("input.png", Bytes::from_static(b"..."))?
    .content_type("image/png")?;

let variations = client
    .images()
    .variation(
        CreateImageVariationRequest::builder()
            .image(image)
            .model("gpt-image-1")
            .build()?,
    )
    .await?;
```

## Audio

### Speech

```rust
use futures_util::TryStreamExt;
use linger_openai_sdk::CreateSpeechRequest;

let speech = client
    .audio()
    .speech()
    .create(
        CreateSpeechRequest::builder()
            .model("gpt-4o-mini-tts")
            .voice("alloy")
            .input("你好，这是一段语音。")
            .build()?,
    )
    .await?;

let audio_bytes = speech.into_stream().try_concat().await?;
```

### Transcriptions 和 Translations

```rust
use bytes::Bytes;
use linger_openai_sdk::{AudioUpload, CreateTranscriptionRequest};

let audio = AudioUpload::from_bytes("speech.wav", Bytes::from_static(b"..."))?
    .content_type("audio/wav")?;

let transcription = client
    .audio()
    .transcriptions()
    .create(
        CreateTranscriptionRequest::builder()
            .file(audio)
            .model("gpt-4o-transcribe")
            .build()?,
    )
    .await?;
```

翻译：

```rust
use linger_openai_sdk::CreateTranslationRequest;

let translation = client
    .audio()
    .translations()
    .create(
        CreateTranslationRequest::builder()
            .file(audio)
            .model("whisper-1")
            .build()?,
    )
    .await?;
```

### Voice consents 和 Voices

```rust
use linger_openai_sdk::{CreateVoiceConsentRequest, CreateVoiceRequest};

let consent = client
    .audio()
    .voice_consents()
    .create(
        CreateVoiceConsentRequest::builder()
            .name("speaker consent")
            .language("zh-CN")
            .recording(audio)
            .build()?,
    )
    .await?;

let voices = client.audio().voice_consents().list().await?;
```

自定义 voice 创建：

```rust
let voice = client
    .audio()
    .voices()
    .create(
        CreateVoiceRequest::builder()
            .name("Narrator")
            .consent("voice_consent_...")
            .audio_sample(audio)
            .build()?,
    )
    .await?;
```

## Videos

### 创建视频

```rust
use linger_openai_sdk::CreateVideoRequest;

let video = client
    .videos()
    .create(
        CreateVideoRequest::builder()
            .prompt("一只猫在钢琴前演奏，电影质感")
            .model("sora-2")
            .size("1280x720")
            .seconds("8")
            .build()?,
    )
    .await?;
```

### 查询、下载、删除

```rust
use futures_util::TryStreamExt;
use linger_openai_sdk::VideoContentVariant;

let page = client.videos().list().await?;
let video = client.videos().retrieve("video_123").await?;

let content = client
    .videos()
    .content("video_123", Some(VideoContentVariant::Video))
    .await?;
let bytes = content.into_stream().try_concat().await?;

let deleted = client.videos().delete("video_123").await?;
```

### 编辑、扩展、Remix

```rust
use linger_openai_sdk::{
    CreateVideoEditRequest, CreateVideoExtensionRequest, CreateVideoRemixRequest,
};

let edited = client
    .videos()
    .edit(
        CreateVideoEditRequest::builder()
            .video_id("video_123")
            .prompt("把背景改成夜晚城市")
            .build()?,
    )
    .await?;

let extended = client
    .videos()
    .extend(
        CreateVideoExtensionRequest::builder()
            .video_id("video_123")
            .prompt("继续同一镜头")
            .seconds("4")
            .build()?,
    )
    .await?;

let remix = client
    .videos()
    .remix(
        "video_123",
        CreateVideoRemixRequest::builder()
            .prompt("改成水彩动画风格")
            .build()?,
    )
    .await?;
```

### Video Characters

```rust
use bytes::Bytes;
use linger_openai_sdk::{CreateVideoCharacterRequest, VideoUpload};

let upload = VideoUpload::from_bytes("person.mp4", Bytes::from_static(b"..."))?
    .content_type("video/mp4")?;

let character = client
    .videos()
    .characters()
    .create(
        CreateVideoCharacterRequest::builder()
            .name("Presenter")
            .video(upload)
            .build()?,
    )
    .await?;

let character = client.videos().characters().retrieve("char_123").await?;
```

## Realtime

### Realtime sessions 和 client secrets

```rust
use linger_openai_sdk::{
    CreateRealtimeClientSecretRequest, RealtimeSessionConfig,
};

let session = RealtimeSessionConfig::builder("realtime")
    .model("gpt-realtime")
    .extra("instructions", serde_json::json!("回答要简短。"))
    .build()?;

let secret = client
    .realtime()
    .client_secrets()
    .create(
        CreateRealtimeClientSecretRequest::builder()
            .session(session)
            .build()?,
    )
    .await?;

println!("ephemeral secret: {}", secret.value.as_str());
```

直接创建 realtime session：

```rust
use linger_openai_sdk::CreateRealtimeSessionRequest;

let session = client
    .realtime()
    .sessions()
    .create(
        CreateRealtimeSessionRequest::builder()
            .model("gpt-realtime")
            .extra("modalities", serde_json::json!(["audio", "text"]))
            .build()?,
    )
    .await?;
```

### WebRTC call

```rust
use linger_openai_sdk::{
    CreateRealtimeCallRequest, RealtimeCallBodyFormat, RealtimeSessionConfig,
};

let session = RealtimeSessionConfig::builder("realtime")
    .model("gpt-realtime")
    .build()?;

let answer = client
    .realtime()
    .calls()
    .create(
        CreateRealtimeCallRequest::builder()
            .sdp("v=0\r\n...")
            .session(session)
            .build()?,
    )
    .await?;

println!("SDP answer: {}", answer.sdp);
println!("call location: {:?}", answer.location);
```

如果你已经使用 ephemeral session token，并且只需要发送 raw SDP：

```rust
let answer = client
    .realtime()
    .calls()
    .create(
        CreateRealtimeCallRequest::builder()
            .sdp("v=0\r\n...")
            .body_format(RealtimeCallBodyFormat::Sdp)
            .build()?,
    )
    .await?;
```

Call 控制：

```rust
use linger_openai_sdk::{CreateRealtimeCallReferRequest, RejectRealtimeCallRequest};

client.realtime().calls().hangup("call_123").await?;
client.realtime().calls().reject("call_123").await?;

client
    .realtime()
    .calls()
    .reject_with(
        "call_123",
        RejectRealtimeCallRequest::builder()
            .status_code(486)
            .build()?,
    )
    .await?;

client
    .realtime()
    .calls()
    .refer(
        "call_123",
        CreateRealtimeCallReferRequest::builder()
            .target_uri("tel:+14155550123")
            .build()?,
    )
    .await?;
```

## Vector Stores

```rust
use linger_openai_sdk::{CreateVectorStoreRequest, CreateVectorStoreFileRequest};

let store = client
    .vector_stores()
    .create(
        CreateVectorStoreRequest::builder()
            .name("docs")
            .build()?,
    )
    .await?;

let file = client
    .vector_stores()
    .files(&store.id)
    .create(
        CreateVectorStoreFileRequest::builder()
            .file_id("file-abc123")
            .build()?,
    )
    .await?;

let results = client
    .vector_stores()
    .search(&store.id, request)
    .await?;
```

支持 vector store 的 create/list/retrieve/modify/search/delete，文件 create/list/retrieve/content/modify/delete，以及 file batch create/retrieve/cancel/list_files。

## Conversations

```rust
use linger_openai_sdk::{CreateConversationRequest, CreateConversationItemRequest};

let conversation = client
    .conversations()
    .create(CreateConversationRequest::builder().build()?)
    .await?;

let item = client
    .conversations()
    .items(&conversation.id)
    .create(
        CreateConversationItemRequest::builder()
            .item(serde_json::json!({
                "type": "message",
                "role": "user",
                "content": "继续上一次的问题"
            }))
            .build()?,
    )
    .await?;
```

支持 conversation create/retrieve/modify/delete，以及 item create/list/retrieve/delete。

## Assistants 和 Threads

Assistants/Threads 属于 OpenAI beta API，SDK 会自动加相应 beta header。

```rust
use linger_openai_sdk::{CreateAssistantRequest, CreateThreadRequest};

let assistant = client
    .assistants()
    .create(
        CreateAssistantRequest::builder()
            .model("gpt-4.1")
            .name("Support assistant")
            .build()?,
    )
    .await?;

let thread = client
    .threads()
    .create(CreateThreadRequest::builder().build()?)
    .await?;
```

Thread messages：

```rust
use linger_openai_sdk::CreateThreadMessageRequest;

let message = client
    .threads()
    .messages(&thread.id)
    .create(
        CreateThreadMessageRequest::builder()
            .role("user")
            .content("帮我总结这个文件")
            .build()?,
    )
    .await?;
```

Runs 和 run steps：

```rust
use linger_openai_sdk::CreateThreadRunRequest;

let run = client
    .threads()
    .runs(&thread.id)
    .create(
        CreateThreadRunRequest::builder()
            .assistant_id(&assistant.id)
            .build()?,
    )
    .await?;

let steps = client.threads().runs(&thread.id).steps(&run.id).list().await?;
```

## Batches

```rust
use linger_openai_sdk::CreateBatchRequest;

let batch = client
    .batches()
    .create(
        CreateBatchRequest::builder()
            .input_file_id("file-abc123")
            .endpoint("/v1/responses")
            .completion_window("24h")
            .build()?,
    )
    .await?;

let page = client.batches().list().await?;
let batch = client.batches().retrieve("batch_abc123").await?;
let cancelled = client.batches().cancel("batch_abc123").await?;
```

## Fine-tuning

```rust
use linger_openai_sdk::CreateFineTuningJobRequest;

let job = client
    .fine_tuning()
    .jobs()
    .create(
        CreateFineTuningJobRequest::builder()
            .model("gpt-4.1-mini")
            .training_file("file-abc123")
            .build()?,
    )
    .await?;

let jobs = client.fine_tuning().jobs().list().await?;
let events = client.fine_tuning().jobs().list_events(&job.id).await?;
let checkpoints = client.fine_tuning().jobs().list_checkpoints(&job.id).await?;
let cancelled = client.fine_tuning().jobs().cancel(&job.id).await?;
```

还支持：

- `fine_tuning().jobs().pause(id)`
- `fine_tuning().jobs().resume(id)`
- `fine_tuning().checkpoints().permissions(checkpoint).create/list/retrieve/delete`
- `fine_tuning().alpha().graders().run(...)`
- `fine_tuning().alpha().graders().validate(...)`

## Evals

```rust
use linger_openai_sdk::{CreateEvalRequest, CreateEvalRunRequest};

let eval = client
    .evals()
    .create(
        CreateEvalRequest::builder()
            .name("quality-check")
            .data_source_config(serde_json::json!({
                "type": "custom"
            }))
            .testing_criterion(serde_json::json!({
                "type": "string_check",
                "name": "contains-answer"
            }))
            .build()?,
    )
    .await?;

let run = client
    .evals()
    .runs(&eval.id)
    .create(
        CreateEvalRunRequest::builder()
            .data_source(serde_json::json!({
                "type": "completions",
                "source": { "type": "file_id", "id": "file-abc123" }
            }))
            .build()?,
    )
    .await?;

let output_items = client.evals().runs(&eval.id).output_items(&run.id).list().await?;
```

支持 eval create/list/retrieve/modify/delete，run create/list/retrieve/cancel/delete，以及 output item list/retrieve。

## Containers

```rust
use bytes::Bytes;
use linger_openai_sdk::{ContainerFileUpload, CreateContainerFileRequest, CreateContainerRequest};

let container = client
    .containers()
    .create(
        CreateContainerRequest::builder()
            .name("python-tools")
            .build()?,
    )
    .await?;

let upload = ContainerFileUpload::from_bytes("script.py", Bytes::from_static(b"print(1)"))?
    .content_type("text/x-python")?;

let file = client
    .containers()
    .files(&container.id)
    .create(
        CreateContainerFileRequest::builder()
            .file(upload)
            .build()?,
    )
    .await?;
```

支持 containers create/list/retrieve/delete，以及 container files create/list/retrieve/delete/content。

## Skills

```rust
use bytes::Bytes;
use linger_openai_sdk::{CreateSkillRequest, SkillUpload};

let bundle = SkillUpload::from_bytes("skill.zip", Bytes::from_static(b"..."))?;

let skill = client
    .skills()
    .create(
        CreateSkillRequest::builder()
            .file(bundle)
            .build()?,
    )
    .await?;
```

支持：

- skills create/list/retrieve/update/delete/content
- skill versions create/list/retrieve/delete/content

## ChatKit

ChatKit 属于 beta API，SDK 会自动加相应 beta header。

```rust
use linger_openai_sdk::{ChatKitWorkflowParam, CreateChatKitSessionRequest};

let session = client
    .chatkit()
    .sessions()
    .create(
        CreateChatKitSessionRequest::builder()
            .workflow(ChatKitWorkflowParam::new("workflow_alpha"))
            .user("user_123")
            .build()?,
    )
    .await?;

let threads = client.chatkit().threads().list().await?;
let thread = client.chatkit().threads().retrieve("cthr_123").await?;
let items = client.chatkit().threads().list_items("cthr_123").await?;
let deleted = client.chatkit().threads().delete("cthr_123").await?;
```

## Webhooks

`WebhookVerifier` 用于验证 OpenAI webhook 签名并解析 payload。

```rust
use linger_openai_sdk::{HeaderMap, WebhookVerifier};
use serde_json::Value;

let verifier = WebhookVerifier::new("whsec_...")?;
verifier.verify(&headers, body_bytes)?;

let event: Value = verifier.parse(&headers, body_bytes)?;
```

签名错误、缺失 header、secret 泄漏等情况会走结构化错误路径。Webhook secret 不会在 Debug 输出中泄漏。

## 重试和传输层

SDK 的默认重试策略保守处理瞬时错误，例如连接失败、超时、`408`、`409`、`429` 和 `5xx`，并尊重 `Retry-After`。

```rust
use linger_openai_sdk::{ClientConfig, RetryPolicy};

let retry_policy = RetryPolicy {
    max_retries: 2,
    ..RetryPolicy::default()
};

let config = ClientConfig::builder()
    .api_key("sk-...")
    .retry_policy(retry_policy)
    .build()?;
```

非幂等 POST 默认不会无限重试。重试耗尽会返回 `ErrorKind::RetryExhausted`，保留尝试次数和最后一次错误。

自定义传输层可以实现 `Transport`：

```rust
use linger_openai_sdk::{HttpRequest, HttpResponse, LingerError, Transport};
use std::future::Future;
use std::pin::Pin;

struct MyTransport;

impl Transport for MyTransport {
    fn send(
        &self,
        request: HttpRequest,
    ) -> Pin<Box<dyn Future<Output = Result<HttpResponse, LingerError>> + Send + '_>> {
        Box::pin(async move {
            let _ = request;
            Err(LingerError::transport("custom transport is not wired yet"))
        })
    }
}
```

## 当前范围限制

当前 SDK 已覆盖 OpenAI 官方文档中的主要用户侧功能，包括 Responses、Chat Completions、Completions、Embeddings、Moderations、Models、Files、Uploads、Images、Audio、Videos、Realtime、Vector Stores、Conversations、Assistants/Threads、Batches、Fine-tuning、Evals、Containers、Skills、ChatKit 和 Webhooks。

当前不作为已实现范围声明：

- Organization/Admin/Projects 管理类 API
- 已弃用且不再作为主要使用路径的 Node SDK 方法
- live API 测试默认不启用，避免消耗额度或要求网络

更改 OpenAI API 行为时，应优先参考当前官方文档和官方 schema；如果官方行为发生变化，请同步更新类型、测试和文档。
