# linger-openai-sdk Usage Guide

`linger-openai-sdk` is a Rust-native SDK for OpenAI APIs. It focuses on the current major user-facing OpenAI API surfaces and provides request builders, typed responses, streaming events, file and multipart upload support, structured errors, retry configuration, timeout error classification, redacted diagnostics, and a replaceable transport boundary.

This SDK currently documents and implements the main user-facing APIs. Organization/Admin/Projects management APIs are intentionally outside the current supported scope. Deprecated Node SDK-only methods are also not a priority for this crate.

## Table of Contents

- [Installation](#installation)
- [Quick Start](#quick-start)
- [Client Configuration](#client-configuration)
- [Error Handling](#error-handling)
- [Responses API](#responses-api)
- [Chat Completions](#chat-completions)
- [Completions](#completions)
- [Embeddings](#embeddings)
- [Moderations](#moderations)
- [Models](#models)
- [Files and Uploads](#files-and-uploads)
- [Images](#images)
- [Audio](#audio)
- [Videos](#videos)
- [Realtime](#realtime)
- [Vector Stores](#vector-stores)
- [Conversations](#conversations)
- [Assistants and Threads](#assistants-and-threads)
- [Batches](#batches)
- [Fine-tuning](#fine-tuning)
- [Evals](#evals)
- [Containers](#containers)
- [Skills](#skills)
- [ChatKit](#chatkit)
- [Webhooks](#webhooks)
- [Retries and Transport](#retries-and-transport)
- [Current Scope Limits](#current-scope-limits)

## Installation

This repository is currently used as a local crate. Add it as a path dependency:

```toml
[dependencies]
linger-openai-sdk = { path = "../linger-openai-sdk" }
```

Default features enable the `reqwest` transport and `rustls`:

```toml
[dependencies]
linger-openai-sdk = { path = "../linger-openai-sdk", features = ["reqwest-transport", "rustls-tls"] }
```

To disable the default transport and provide your own `Transport` implementation:

```toml
[dependencies]
linger-openai-sdk = { path = "../linger-openai-sdk", default-features = false }
```

Minimum supported Rust version: `1.82`.

## Quick Start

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
                .input("Explain Rust in one sentence.")
                .build()?,
        )
        .await?;

    println!("{}", response.output_text());
    Ok(())
}
```

The SDK exposes async APIs. The default transport uses `reqwest`, but the core public API is not tied to a specific async runtime.

## Client Configuration

The simplest client:

```rust
use linger_openai_sdk::Client;

let client = Client::new("sk-...")?;
```

Use `ClientConfig` for organization, project, base URL, and retry policy configuration. Custom configuration currently takes an explicit transport:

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

To plug in a custom HTTP client:

```rust
use linger_openai_sdk::{Client, ClientConfig, SharedTransport};

let client = Client::with_config_and_transport(config, transport);
```

Your custom transport must implement the `Transport` trait.
To configure lower-level connect, request, or read timeouts, create a custom `reqwest::Client`, wrap it with `ReqwestTransport::new(client)`, and pass it through `with_config_and_transport`.

## Error Handling

All SDK methods return `Result<T, LingerError>`. Errors are structured and are not flattened into strings.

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

The SDK preserves useful diagnostic fields such as HTTP status, request id, response headers, and OpenAI error type/code/param/message. Sensitive headers and secrets are redacted in Debug and diagnostic paths.

## Responses API

Responses is the primary generation API. The SDK supports create, retrieve, cancel, delete, input item listing, input token counting, context compaction, and SSE streaming.

### Create a Response

```rust
use linger_openai_sdk::{Client, CreateResponseRequest};

let response = client
    .responses()
    .create(
        CreateResponseRequest::builder()
            .model("gpt-5.1")
            .input("Write a three-line release announcement.")
            .instructions("Keep it concise.")
            .build()?,
    )
    .await?;

println!("{}", response.output_text());
```

### Common Parameters

```rust
use linger_openai_sdk::{
    CreateResponseRequest, ResponseReasoning, ResponseReasoningEffort,
    ResponseTextConfig, ResponseTextVerbosity,
};

let request = CreateResponseRequest::builder()
    .model("gpt-5.1")
    .input("Analyze the likely cause of this log error.")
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

### Tools

Responses supports function tools, file search, web search, code interpreter, image generation, MCP, computer, shell, local shell, apply patch, custom, namespace, tool search, and related tool-choice shapes.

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
    .input("Is today a good day to run in Seattle?")
    .tools([weather_tool])
    .tool_choice(ResponseToolChoice::Auto)
    .build()?;
```

### Streaming

```rust
use futures_util::StreamExt;
use linger_openai_sdk::{CreateResponseRequest, ResponseStreamEvent};

let mut stream = client
    .responses()
    .create_stream(
        CreateResponseRequest::builder()
            .model("gpt-5.1")
            .input("Stream a short story step by step.")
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

Streaming events are decoded incrementally. The SDK does not buffer the full SSE response before producing events.

### Other Responses Methods

```rust
let response = client.responses().retrieve("resp_123").await?;
let cancelled = client.responses().cancel("resp_123").await?;
let deleted = client.responses().delete("resp_123").await?;
let input_items = client.responses().list_input_items("resp_123").await?;
```

Input token counting:

```rust
use linger_openai_sdk::CreateResponseInputTokensRequest;

let tokens = client
    .responses()
    .input_tokens()
    .count(
        CreateResponseInputTokensRequest::builder()
            .model("gpt-5.1")
            .input("Text to count")
            .build()?,
    )
    .await?;
```

Context compaction:

```rust
use linger_openai_sdk::CompactResponseRequest;

let compacted = client
    .responses()
    .compact(
        CompactResponseRequest::builder()
            .model("gpt-5.1")
            .input("Long conversation context")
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
            .message(ChatMessage::system("You are a concise assistant."))
            .message(ChatMessage::user("Show me a Rust async example."))
            .build()?,
    )
    .await?;

if let Some(choice) = completion.choices.first() {
    println!("{:?}", choice.message.content);
}
```

Stored chat completions:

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

Streaming completions:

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
            .input(EmbeddingInput::String("Text to embed".to_string()))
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
            .input(ModerationInput::Text("Content to classify".to_string()))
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

## Files and Uploads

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

Other file operations:

```rust
let files = client.files().list().await?;
let file = client.files().retrieve("file-abc123").await?;
let content = client.files().content("file-abc123").await?;
let deleted = client.files().delete("file-abc123").await?;
```

Downloaded content is returned as an incremental stream:

```rust
use futures_util::TryStreamExt;

let content = client.files().content("file-abc123").await?;
let bytes = content.into_stream().try_concat().await?;
```

### Uploads

Uploads are useful for large multipart file uploads:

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

You can also cancel an upload:

```rust
let cancelled = client.uploads().cancel("upload_abc123").await?;
```

## Images

### Image Generation

```rust
use linger_openai_sdk::CreateImageRequest;

let images = client
    .images()
    .generate(
        CreateImageRequest::builder()
            .model("gpt-image-1")
            .prompt("A minimal illustration of the Rust logo")
            .size("1024x1024")
            .build()?,
    )
    .await?;
```

### Edits and Variations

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
            .input("Hello, this is a speech sample.")
            .build()?,
    )
    .await?;

let audio_bytes = speech.into_stream().try_concat().await?;
```

### Transcriptions and Translations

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

Translations:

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

### Voice Consents and Voices

```rust
use linger_openai_sdk::{CreateVoiceConsentRequest, CreateVoiceRequest};

let consent = client
    .audio()
    .voice_consents()
    .create(
        CreateVoiceConsentRequest::builder()
            .name("speaker consent")
            .language("en-US")
            .recording(audio)
            .build()?,
    )
    .await?;

let consents = client.audio().voice_consents().list().await?;
```

Custom voice creation:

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

### Create a Video

```rust
use linger_openai_sdk::CreateVideoRequest;

let video = client
    .videos()
    .create(
        CreateVideoRequest::builder()
            .prompt("A cinematic shot of a cat playing piano")
            .model("sora-2")
            .size("1280x720")
            .seconds("8")
            .build()?,
    )
    .await?;
```

### List, Retrieve, Download, Delete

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

### Edit, Extend, Remix

```rust
use linger_openai_sdk::{
    CreateVideoEditRequest, CreateVideoExtensionRequest, CreateVideoRemixRequest,
};

let edited = client
    .videos()
    .edit(
        CreateVideoEditRequest::builder()
            .video_id("video_123")
            .prompt("Change the background to a nighttime city")
            .build()?,
    )
    .await?;

let extended = client
    .videos()
    .extend(
        CreateVideoExtensionRequest::builder()
            .video_id("video_123")
            .prompt("Continue the same shot")
            .seconds("4")
            .build()?,
    )
    .await?;

let remix = client
    .videos()
    .remix(
        "video_123",
        CreateVideoRemixRequest::builder()
            .prompt("Turn it into watercolor animation")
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

### Realtime Sessions and Client Secrets

```rust
use linger_openai_sdk::{
    CreateRealtimeClientSecretRequest, RealtimeSessionConfig,
};

let session = RealtimeSessionConfig::builder("realtime")
    .model("gpt-realtime")
    .extra("instructions", serde_json::json!("Answer briefly."))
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

Create a realtime session directly:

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

### WebRTC Call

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

If you already have an ephemeral session token and only need to send raw SDP:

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

Call control:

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

Supported vector store operations include create/list/retrieve/modify/search/delete, file create/list/retrieve/content/modify/delete, and file batch create/retrieve/cancel/list_files.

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
                "content": "Continue from the previous question"
            }))
            .build()?,
    )
    .await?;
```

Supported operations: conversation create/retrieve/modify/delete and item create/list/retrieve/delete.

## Assistants and Threads

Assistants and Threads are OpenAI beta APIs. The SDK adds the required beta header automatically.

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

Thread messages:

```rust
use linger_openai_sdk::CreateThreadMessageRequest;

let message = client
    .threads()
    .messages(&thread.id)
    .create(
        CreateThreadMessageRequest::builder()
            .role("user")
            .content("Summarize this file")
            .build()?,
    )
    .await?;
```

Runs and run steps:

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

Also supported:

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

Supported eval operations include eval create/list/retrieve/modify/delete, run create/list/retrieve/cancel/delete, and output item list/retrieve.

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

Supported operations: containers create/list/retrieve/delete and container files create/list/retrieve/delete/content.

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

Supported operations:

- skills create/list/retrieve/update/delete/content
- skill versions create/list/retrieve/delete/content

## ChatKit

ChatKit is a beta API. The SDK adds the required beta header automatically.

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

`WebhookVerifier` verifies OpenAI webhook signatures and parses payloads.

```rust
use linger_openai_sdk::{HeaderMap, WebhookVerifier};
use serde_json::Value;

let verifier = WebhookVerifier::new("whsec_...")?;
verifier.verify(&headers, body_bytes)?;

let event: Value = verifier.parse(&headers, body_bytes)?;
```

Missing headers, invalid signatures, and related verification errors use the structured SDK error path. Webhook secrets are not leaked in Debug output.

## Retries and Transport

The default retry policy conservatively retries transient failures such as connection failures, timeouts, `408`, `409`, `429`, and `5xx`, and respects `Retry-After`.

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

Non-idempotent POST requests are not retried indefinitely by default. Retry exhaustion returns `ErrorKind::RetryExhausted` and preserves both the attempt count and the last error.

Custom transport implementations can implement `Transport`:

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

## Current Scope Limits

The SDK currently covers the main user-facing OpenAI documentation surfaces: Responses, Chat Completions, Completions, Embeddings, Moderations, Models, Files, Uploads, Images, Audio, Videos, Realtime, Vector Stores, Conversations, Assistants/Threads, Batches, Fine-tuning, Evals, Containers, Skills, ChatKit, and Webhooks.

The following are not claimed as implemented scope:

- Organization/Admin/Projects management APIs
- Deprecated Node SDK methods that are no longer the primary usage path
- Live OpenAI API tests by default, to avoid requiring network access or consuming API quota

When changing OpenAI API behavior, prefer current official documentation and official schema inputs first, then update SDK types, tests, and docs together.
