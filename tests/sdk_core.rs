use bytes::Bytes;
use futures::executor::block_on;
use futures_util::{stream, StreamExt, TryStreamExt};
use linger_openai_sdk::{
    ApiError, Assistant, AssistantDeletion, AssistantListOrder, AssistantListRequest,
    AssistantPage, AudioSpeechResponse, AudioTranscription, AudioTranslation, AudioUpload,
    AudioVoice, AudioVoiceConsent, AudioVoiceConsentDeletion, AudioVoiceConsentListRequest,
    AudioVoiceConsentPage, Batch, BatchListPage, ChatCompletion, ChatCompletionDeletion,
    ChatCompletionMessagePage, ChatCompletionPage, ChatKitSession, ChatKitSessionExpiration,
    ChatKitSessionRateLimitOverrides, ChatKitThread, ChatKitThreadDeletion, ChatKitThreadItemPage,
    ChatKitThreadPage, ChatKitWorkflowParam, ChatMessage, Client, ClientConfig,
    CompactResponseRequest, CompleteUploadRequest, Completion, CompletionPrompt,
    CompletionStreamEvent, Container, ContainerDeletion, ContainerFile, ContainerFileContent,
    ContainerFileDeletion, ContainerFilePage, ContainerFileUpload, ContainerPage, Conversation,
    ConversationDeletion, ConversationItem, ConversationItemDeletion, ConversationItemPage,
    CreateAssistantRequest, CreateBatchRequest, CreateChatCompletionRequest,
    CreateChatKitSessionRequest, CreateCompletionRequest, CreateContainerFileRequest,
    CreateContainerRequest, CreateConversationItemRequest, CreateConversationRequest,
    CreateEmbeddingRequest, CreateEvalRequest, CreateEvalRunRequest, CreateFileRequest,
    CreateFineTuningJobRequest, CreateImageEditRequest, CreateImageRequest,
    CreateImageVariationRequest, CreateModerationRequest, CreateRealtimeCallReferRequest,
    CreateRealtimeCallRequest, CreateRealtimeClientSecretRequest, CreateRealtimeSessionRequest,
    CreateRealtimeTranscriptionSessionRequest, CreateRealtimeTranslationClientSecretRequest,
    CreateRealtimeTranslationSessionRequest, CreateResponseInputTokensRequest,
    CreateResponseRequest, CreateSkillRequest, CreateSkillVersionRequest, CreateSpeechRequest,
    CreateThreadAndRunRequest, CreateThreadMessageRequest, CreateThreadRequest,
    CreateThreadRunRequest, CreateTranscriptionRequest, CreateTranslationRequest,
    CreateUploadPartRequest, CreateUploadRequest, CreateVectorStoreFileBatchRequest,
    CreateVectorStoreFileRequest, CreateVectorStoreRequest, CreateVectorStoreSearchRequest,
    CreateVideoCharacterRequest, CreateVideoEditRequest, CreateVideoExtensionRequest,
    CreateVideoRemixRequest, CreateVideoRequest, CreateVoiceConsentRequest, CreateVoiceRequest,
    EmbeddingEncodingFormat, EmbeddingInput, EmbeddingResponse, ErrorKind, Eval, EvalDeletion,
    EvalPage, EvalRun, EvalRunDeletion, EvalRunOutputItem, EvalRunOutputItemPage, EvalRunPage,
    FileDeletion, FileExpirationPolicy, FileObject, FileUpload, FilesPage,
    FineTuningCheckpointPage, FineTuningCheckpointPermissionDeletion,
    FineTuningCheckpointPermissionPage, FineTuningEventPage, FineTuningGraderRun,
    FineTuningGraderValidation, FineTuningJob, FineTuningJobPage, HeaderMap, HttpMethod,
    HttpRequest, HttpResponse, ImageInput, ImageUpload, ImagesResponse, LingerError, Model,
    ModelDeletion, ModelsPage, ModerationCreateResponse, ModerationInput, ModerationInputItem,
    ModifyAssistantRequest, ModifyChatCompletionRequest, ModifyConversationRequest,
    ModifyEvalRequest, ModifyThreadMessageRequest, ModifyThreadRequest, ModifyThreadRunRequest,
    ModifyVectorStoreFileRequest, ModifyVectorStoreRequest, RealtimeCallBodyFormat,
    RealtimeCallSdpAnswer, RealtimeClientSecret, RealtimeSession, RealtimeSessionConfig,
    RealtimeTranscriptionSession, RealtimeTranslationClientSecret, RejectRealtimeCallRequest,
    ResponseAllowedToolsMode, ResponseApplyPatchTool, ResponseCodeInterpreterMemoryLimit,
    ResponseCodeInterpreterTool, ResponseCompaction, ResponseComputerEnvironment,
    ResponseComputerTool, ResponseContextManagement, ResponseConversation, ResponseCustomTool,
    ResponseCustomToolFormat, ResponseCustomToolGrammarSyntax, ResponseDeletion,
    ResponseFileSearchTool, ResponseFunctionTool, ResponseHostedToolChoice,
    ResponseImageGenerationAction, ResponseImageGenerationBackground,
    ResponseImageGenerationInputFidelity, ResponseImageGenerationMask,
    ResponseImageGenerationModeration, ResponseImageGenerationOutputFormat,
    ResponseImageGenerationQuality, ResponseImageGenerationTool, ResponseInclude,
    ResponseInputItem, ResponseInputItemsPage, ResponseInputTokens, ResponseLocalShellTool,
    ResponseMcpApprovalFilter, ResponseMcpApprovalMode, ResponseMcpConnector,
    ResponseMcpRequireApproval, ResponseMcpTool, ResponseMcpToolFilter, ResponseModeration,
    ResponseNamespaceTool, ResponsePrompt, ResponsePromptCacheRetention, ResponseReasoning,
    ResponseReasoningEffort, ResponseReasoningSummary, ResponseServiceTier, ResponseShellTool,
    ResponseStreamEvent, ResponseTextConfig, ResponseTextFormat, ResponseTextVerbosity,
    ResponseToolChoice, ResponseToolSearchExecution, ResponseToolSearchTool, ResponseTruncation,
    ResponseWebSearchContextSize, ResponseWebSearchTool, RetryDecision, RetryPolicy,
    RunFineTuningGraderRequest, RunStep, RunStepListOrder, RunStepListRequest, RunStepPage,
    RunStepRetrieveRequest, SharedTransport, Skill, SkillContent, SkillDeletion, SkillListOrder,
    SkillListRequest, SkillPage, SkillUpload, SkillVersion, SkillVersionDeletion,
    SkillVersionListOrder, SkillVersionListRequest, SkillVersionPage, StreamOptions,
    SubmitToolOutputsRequest, Thread, ThreadDeletion, ThreadMessage, ThreadMessageDeletion,
    ThreadMessageListOrder, ThreadMessageListRequest, ThreadMessagePage, ThreadRun,
    ThreadRunListOrder, ThreadRunListRequest, ThreadRunPage, Transport, UpdateSkillRequest,
    UpdateVoiceConsentRequest, Upload, UploadPart, UploadPartData, UploadStatus,
    ValidateFineTuningGraderRequest, VectorStore, VectorStoreDeletion, VectorStoreFile,
    VectorStoreFileBatch, VectorStoreFileContentPage, VectorStoreFileDeletion, VectorStoreFilePage,
    VectorStorePage, VectorStoreSearchPage, Video, VideoCharacter, VideoContent,
    VideoContentVariant, VideoDeletion, VideoPage, VideoUpload, WebhookVerifier,
};
use serde_json::json;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Default)]
struct MockTransport {
    requests: Arc<Mutex<Vec<HttpRequest>>>,
    responses: Arc<Mutex<Vec<HttpResponse>>>,
}

impl MockTransport {
    fn push_json(&self, status: u16, headers: &[(&str, &str)], body: serde_json::Value) {
        self.responses
            .lock()
            .unwrap()
            .push(HttpResponse::from_bytes(
                status,
                headers,
                Bytes::from(body.to_string()),
            ));
    }

    fn push_bytes(&self, status: u16, headers: &[(&str, &str)], body: impl Into<Bytes>) {
        self.responses
            .lock()
            .unwrap()
            .push(HttpResponse::from_bytes(status, headers, body.into()));
    }

    fn first_request(&self) -> HttpRequest {
        self.requests.lock().unwrap().remove(0)
    }

    fn request_count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
}

fn collect_request_body(request: HttpRequest) -> Bytes {
    block_on(async move {
        let body = request.into_body().expect("request body");
        let chunks: Vec<Bytes> = body.into_stream().try_collect().await.unwrap();
        let mut body = Vec::new();
        for chunk in chunks {
            body.extend_from_slice(&chunk);
        }
        Bytes::from(body)
    })
}

fn collect_body_stream(stream: linger_openai_sdk::transport::BodyStream) -> Bytes {
    block_on(async move {
        let chunks: Vec<Bytes> = stream.try_collect().await.unwrap();
        let mut body = Vec::new();
        for chunk in chunks {
            body.extend_from_slice(&chunk);
        }
        Bytes::from(body)
    })
}

impl Transport for MockTransport {
    fn send(
        &self,
        request: HttpRequest,
    ) -> Pin<Box<dyn Future<Output = Result<HttpResponse, LingerError>> + Send + '_>> {
        Box::pin(async move {
            self.requests.lock().unwrap().push(request);
            self.responses
                .lock()
                .unwrap()
                .pop()
                .ok_or_else(|| LingerError::transport("mock response queue is empty"))
        })
    }
}

fn client_with(mock: MockTransport) -> Client {
    client_with_config(
        mock,
        ClientConfig::builder()
            .api_key("sk-test-secret")
            .organization("org-secret")
            .project("proj-secret")
            .build()
            .unwrap(),
    )
}

fn client_with_config(mock: MockTransport, config: ClientConfig) -> Client {
    Client::with_config_and_transport(config, SharedTransport::new(mock))
}

#[derive(Clone, Debug, Default)]
struct RecordingSleeper {
    durations: Arc<Mutex<Vec<Duration>>>,
}

impl RecordingSleeper {
    fn durations(&self) -> Vec<Duration> {
        self.durations.lock().unwrap().clone()
    }
}

impl linger_openai_sdk::RetrySleeper for RecordingSleeper {
    fn sleep(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(async move {
            self.durations.lock().unwrap().push(duration);
        })
    }
}

fn config_with_retry(max_retries: usize, sleeper: RecordingSleeper) -> ClientConfig {
    let mut policy = RetryPolicy::default();
    policy.max_retries = max_retries;
    policy.initial_backoff = Duration::from_millis(10);
    ClientConfig::builder()
        .api_key("sk-test-secret")
        .organization("org-secret")
        .project("proj-secret")
        .retry_policy(policy)
        .retry_sleeper(Arc::new(sleeper))
        .build()
        .unwrap()
}

#[test]
fn response_create_posts_json_to_v1_responses_with_redacted_debug() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_123")],
        json!({
            "id": "resp_123",
            "object": "response",
            "model": "gpt-5.1",
            "output": [
                {
                    "id": "msg_123",
                    "type": "message",
                    "role": "assistant",
                    "content": [
                        {
                            "type": "output_text",
                            "text": "hello"
                        }
                    ]
                }
            ]
        }),
    );
    let client = client_with(mock.clone());

    let response = block_on(
        client.responses().create(
            CreateResponseRequest::builder()
                .model("gpt-5.1")
                .input("Say hello")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(response.id, "resp_123");
    assert_eq!(response.request_id().unwrap().as_str(), "req_123");
    assert_eq!(response.output_text(), "hello");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/responses");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    assert_eq!(request.header("openai-organization"), Some("org-secret"));
    assert_eq!(request.header("openai-project"), Some("proj-secret"));
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({"model":"gpt-5.1","input":"Say hello"})
    );

    let debug = format!("{request:?}");
    assert!(!debug.contains("sk-test-secret"));
    assert!(!debug.contains("org-secret"));
    assert!(!debug.contains("proj-secret"));
    assert!(debug.contains("<redacted>"));
}

#[test]
fn response_create_builder_serializes_instructions() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .instructions("Answer in concise technical prose.")
        .input("Summarize the release notes")
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "instructions": "Answer in concise technical prose.",
            "input": "Summarize the release notes"
        })
    );
}

#[test]
fn response_create_builder_serializes_and_validates_personality() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Write in the requested style")
        .personality("pragmatic")
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Write in the requested style",
            "personality": "pragmatic"
        })
    );

    let blank = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Write in the requested style")
        .personality(" ")
        .build()
        .unwrap_err();
    assert!(matches!(blank.kind(), ErrorKind::InvalidConfig { .. }));

    let too_long = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Write in the requested style")
        .personality("p".repeat(65))
        .build()
        .unwrap_err();
    assert!(matches!(too_long.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn response_create_builder_serializes_previous_response_id() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Continue")
        .previous_response_id("resp_previous")
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Continue",
            "previous_response_id": "resp_previous"
        })
    );
}

#[test]
fn response_create_builder_serializes_conversation_id() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Continue the saved conversation")
        .conversation("conv_abc123")
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Continue the saved conversation",
            "conversation": "conv_abc123"
        })
    );
}

#[test]
fn response_create_builder_serializes_conversation_object() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Continue the saved conversation")
        .conversation(ResponseConversation::object("conv_abc123"))
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Continue the saved conversation",
            "conversation": {
                "id": "conv_abc123"
            }
        })
    );
}

#[test]
fn response_create_builder_serializes_and_validates_prompt_template() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use reusable prompt")
        .prompt(
            ResponsePrompt::new("pmpt_123")
                .version("v2")
                .variable("audience", json!("developers"))
                .variable("tone", json!({ "type": "input_text", "text": "concise" })),
        )
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use reusable prompt",
            "prompt": {
                "id": "pmpt_123",
                "version": "v2",
                "variables": {
                    "audience": "developers",
                    "tone": { "type": "input_text", "text": "concise" }
                }
            }
        })
    );

    let missing_id = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use reusable prompt")
        .prompt(ResponsePrompt::new(" "))
        .build()
        .unwrap_err();
    assert!(matches!(missing_id.kind(), ErrorKind::InvalidConfig { .. }));

    let null_variable = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use reusable prompt")
        .prompt(ResponsePrompt::new("pmpt_123").variable("topic", json!(null)))
        .build()
        .unwrap_err();
    assert!(matches!(
        null_variable.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_rejects_conversation_with_previous_response_id() {
    let error = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Continue the saved conversation")
        .previous_response_id("resp_abc123")
        .conversation("conv_abc123")
        .build()
        .unwrap_err();

    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn response_create_builder_serializes_context_management_compaction() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use managed context")
        .context_management([ResponseContextManagement::compaction()])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use managed context",
            "context_management": [
                {
                    "type": "compaction"
                }
            ]
        })
    );
}

#[test]
fn response_create_builder_serializes_context_management_compact_threshold() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use managed context")
        .context_management([ResponseContextManagement::compaction().compact_threshold(1200)])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use managed context",
            "context_management": [
                {
                    "type": "compaction",
                    "compact_threshold": 1200
                }
            ]
        })
    );
}

#[test]
fn response_create_builder_rejects_context_management_compact_threshold_below_minimum() {
    let error = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use managed context")
        .context_management([ResponseContextManagement::compaction().compact_threshold(999)])
        .build()
        .unwrap_err();

    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn response_create_builder_rejects_empty_context_management() {
    let error = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use managed context")
        .context_management([])
        .build()
        .unwrap_err();

    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn response_create_builder_serializes_moderation_config() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Moderate this response")
        .moderation(ResponseModeration::new("omni-moderation-latest"))
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Moderate this response",
            "moderation": {
                "model": "omni-moderation-latest"
            }
        })
    );
}

#[test]
fn response_create_builder_rejects_empty_moderation_model() {
    let error = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Moderate this response")
        .moderation(ResponseModeration::new(" "))
        .build()
        .unwrap_err();

    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn response_create_builder_serializes_and_validates_max_output_tokens() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Draft a changelog")
        .max_output_tokens(32)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Draft a changelog",
            "max_output_tokens": 32
        })
    );

    let below_documented_minimum = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Draft a changelog")
        .max_output_tokens(15)
        .build()
        .unwrap_err();
    assert!(matches!(
        below_documented_minimum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_store() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Summarize without storing")
        .store(false)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Summarize without storing",
            "store": false
        })
    );
}

#[test]
fn response_create_builder_serializes_background() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Run this later")
        .background(true)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Run this later",
            "background": true
        })
    );
}

#[test]
fn response_create_builder_serializes_max_tool_calls() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use tools sparingly")
        .max_tool_calls(3)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use tools sparingly",
            "max_tool_calls": 3
        })
    );
}

#[test]
fn response_create_builder_serializes_and_validates_metadata() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Attach metadata")
        .metadata("topic", "sdk")
        .metadata("purpose", "test")
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Attach metadata",
            "metadata": {
                "purpose": "test",
                "topic": "sdk"
            }
        })
    );

    let empty_key = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Attach metadata")
        .metadata(" ", "value")
        .build()
        .unwrap_err();
    assert!(matches!(empty_key.kind(), ErrorKind::InvalidConfig { .. }));

    let long_key = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Attach metadata")
        .metadata("k".repeat(65), "value")
        .build()
        .unwrap_err();
    assert!(matches!(long_key.kind(), ErrorKind::InvalidConfig { .. }));

    let long_value = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Attach metadata")
        .metadata("key", "v".repeat(513))
        .build()
        .unwrap_err();
    assert!(matches!(long_value.kind(), ErrorKind::InvalidConfig { .. }));

    let mut too_many = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Attach metadata");
    for index in 0..17 {
        too_many = too_many.metadata(format!("key-{index}"), "value");
    }
    let too_many = too_many.build().unwrap_err();
    assert!(matches!(too_many.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn response_create_builder_serializes_parallel_tool_calls() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use tools one at a time")
        .parallel_tool_calls(false)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use tools one at a time",
            "parallel_tool_calls": false
        })
    );
}

#[test]
fn response_create_builder_serializes_and_validates_temperature() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Make it concise")
        .temperature(0.7)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Make it concise",
            "temperature": 0.7
        })
    );

    let above_documented_maximum = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Make it concise")
        .temperature(2.1)
        .build()
        .unwrap_err();
    assert!(matches!(
        above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_and_validates_top_p() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Make it focused")
        .top_p(0.8)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Make it focused",
            "top_p": 0.8
        })
    );

    let above_documented_maximum = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Make it focused")
        .top_p(1.1)
        .build()
        .unwrap_err();
    assert!(matches!(
        above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_and_validates_top_logprobs() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Return logprobs")
        .top_logprobs(5)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Return logprobs",
            "top_logprobs": 5
        })
    );

    let above_documented_maximum = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Return logprobs")
        .top_logprobs(21)
        .build()
        .unwrap_err();
    assert!(matches!(
        above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_and_validates_text_config() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Return structured output")
        .text(
            ResponseTextConfig::default()
                .format(
                    ResponseTextFormat::json_schema(
                        "answer_schema",
                        json!({
                            "type": "object",
                            "properties": {
                                "answer": { "type": "string" }
                            },
                            "required": ["answer"],
                            "additionalProperties": false
                        }),
                    )
                    .description("Structured answer payload")
                    .strict(true),
                )
                .verbosity(ResponseTextVerbosity::Low),
        )
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Return structured output",
            "text": {
                "format": {
                    "type": "json_schema",
                    "name": "answer_schema",
                    "description": "Structured answer payload",
                    "schema": {
                        "type": "object",
                        "properties": {
                            "answer": { "type": "string" }
                        },
                        "required": ["answer"],
                        "additionalProperties": false
                    },
                    "strict": true
                },
                "verbosity": "low"
            }
        })
    );

    let empty_schema_name = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Return structured output")
        .text(
            ResponseTextConfig::default().format(ResponseTextFormat::json_schema(
                " ",
                json!({"type": "object"}),
            )),
        )
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_schema_name.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_schema = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Return structured output")
        .text(
            ResponseTextConfig::default().format(ResponseTextFormat::json_schema(
                "answer_schema",
                json!(null),
            )),
        )
        .build()
        .unwrap_err();
    assert!(matches!(
        null_schema.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_truncation() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Handle long context")
        .truncation(ResponseTruncation::Auto)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Handle long context",
            "truncation": "auto"
        })
    );

    let disabled = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Fail instead of truncating")
        .truncation(ResponseTruncation::Disabled)
        .build()
        .unwrap();
    assert_eq!(
        serde_json::to_value(disabled).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Fail instead of truncating",
            "truncation": "disabled"
        })
    );
}

#[test]
fn response_create_builder_serializes_reasoning_config() {
    let request = CreateResponseRequest::builder()
        .model("o3-mini")
        .input("Solve carefully")
        .reasoning(
            ResponseReasoning::builder()
                .effort(ResponseReasoningEffort::High)
                .summary(ResponseReasoningSummary::Concise)
                .build(),
        )
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "o3-mini",
            "input": "Solve carefully",
            "reasoning": {
                "effort": "high",
                "summary": "concise"
            }
        })
    );

    let xhigh = ResponseReasoning::builder()
        .effort(ResponseReasoningEffort::XHigh)
        .build();
    assert_eq!(
        serde_json::to_value(xhigh).unwrap(),
        json!({
            "effort": "xhigh"
        })
    );
}

#[test]
fn response_create_builder_serializes_and_validates_tools() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use tools")
        .tools([
            json!({"type": "web_search_preview"}),
            json!({
                "type": "file_search",
                "vector_store_ids": ["vs_123"],
                "max_num_results": 20
            }),
        ])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use tools",
            "tools": [
                {"type": "web_search_preview"},
                {
                    "type": "file_search",
                    "vector_store_ids": ["vs_123"],
                    "max_num_results": 20
                }
            ]
        })
    );

    let null_tool = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use tools")
        .tools([json!(null)])
        .build()
        .unwrap_err();
    assert!(matches!(null_tool.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn response_create_builder_serializes_and_validates_function_tool() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Call a local function")
        .tools([ResponseFunctionTool::new(
            "lookup_weather",
            json!({
                "type": "object",
                "properties": {
                    "city": { "type": "string" }
                },
                "required": ["city"],
                "additionalProperties": false
            }),
        )
        .description("Looks up current weather by city")
        .strict(true)
        .defer_loading(false)])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Call a local function",
            "tools": [
                {
                    "type": "function",
                    "name": "lookup_weather",
                    "description": "Looks up current weather by city",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "city": { "type": "string" }
                        },
                        "required": ["city"],
                        "additionalProperties": false
                    },
                    "strict": true,
                    "defer_loading": false
                }
            ]
        })
    );

    let empty_name = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Call a local function")
        .tools([ResponseFunctionTool::new(" ", json!({"type": "object"}))])
        .build()
        .unwrap_err();
    assert!(matches!(empty_name.kind(), ErrorKind::InvalidConfig { .. }));

    let null_parameters = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Call a local function")
        .tools([ResponseFunctionTool::new("lookup_weather", json!(null))])
        .build()
        .unwrap_err();
    assert!(matches!(
        null_parameters.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_and_validates_file_search_tool() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Search project files")
        .tools([ResponseFileSearchTool::new(["vs_123", "vs_456"])
            .max_num_results(20)
            .ranking_options(json!({
                "ranker": "auto",
                "score_threshold": 0.25
            }))
            .filters(json!({
                "type": "eq",
                "key": "tenant",
                "value": "docs"
            }))])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Search project files",
            "tools": [
                {
                    "type": "file_search",
                    "vector_store_ids": ["vs_123", "vs_456"],
                    "max_num_results": 20,
                    "ranking_options": {
                        "ranker": "auto",
                        "score_threshold": 0.25
                    },
                    "filters": {
                        "type": "eq",
                        "key": "tenant",
                        "value": "docs"
                    }
                }
            ]
        })
    );

    let missing_vector_store = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Search project files")
        .tools([ResponseFileSearchTool::new([" "])])
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_vector_store.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let too_many_results = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Search project files")
        .tools([ResponseFileSearchTool::new(["vs_123"]).max_num_results(51)])
        .build()
        .unwrap_err();
    assert!(matches!(
        too_many_results.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_and_validates_computer_tool() {
    let request = CreateResponseRequest::builder()
        .model("computer-use-preview")
        .input("Use the virtual desktop")
        .tools([
            ResponseComputerTool::computer(),
            ResponseComputerTool::computer_use_preview(
                ResponseComputerEnvironment::Browser,
                1024,
                768,
            ),
        ])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "computer-use-preview",
            "input": "Use the virtual desktop",
            "tools": [
                {"type": "computer"},
                {
                    "type": "computer_use_preview",
                    "environment": "browser",
                    "display_width": 1024,
                    "display_height": 768
                }
            ]
        })
    );

    let zero_width = CreateResponseRequest::builder()
        .model("computer-use-preview")
        .input("Use the virtual desktop")
        .tools([ResponseComputerTool::computer_use_preview(
            ResponseComputerEnvironment::Ubuntu,
            0,
            768,
        )])
        .build()
        .unwrap_err();
    assert!(matches!(zero_width.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn response_create_builder_serializes_local_shell_tool() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Inspect the workspace")
        .tools([ResponseLocalShellTool::new()])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Inspect the workspace",
            "tools": [
                {"type": "local_shell"}
            ]
        })
    );
}

#[test]
fn response_create_builder_serializes_apply_patch_tool() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Patch a file")
        .tools([ResponseApplyPatchTool::new()])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Patch a file",
            "tools": [
                {"type": "apply_patch"}
            ]
        })
    );
}

#[test]
fn response_create_builder_serializes_and_validates_custom_tool() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use custom grammar")
        .tools([ResponseCustomTool::new("sql_query")
            .description("Accepts a small SQL query")
            .format(ResponseCustomToolFormat::grammar(
                ResponseCustomToolGrammarSyntax::Lark,
                "start: /SELECT .*/",
            ))
            .defer_loading(true)])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use custom grammar",
            "tools": [
                {
                    "type": "custom",
                    "name": "sql_query",
                    "description": "Accepts a small SQL query",
                    "format": {
                        "type": "grammar",
                        "syntax": "lark",
                        "definition": "start: /SELECT .*/"
                    },
                    "defer_loading": true
                }
            ]
        })
    );

    assert_eq!(
        serde_json::to_value(ResponseCustomToolFormat::text()).unwrap(),
        json!({"type": "text"})
    );

    let empty_name = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use custom grammar")
        .tools([ResponseCustomTool::new(" ")])
        .build()
        .unwrap_err();
    assert!(matches!(empty_name.kind(), ErrorKind::InvalidConfig { .. }));

    let empty_grammar =
        CreateResponseRequest::builder()
            .model("gpt-5.1")
            .input("Use custom grammar")
            .tools([ResponseCustomTool::new("sql_query").format(
                ResponseCustomToolFormat::grammar(ResponseCustomToolGrammarSyntax::Regex, " "),
            )])
            .build()
            .unwrap_err();
    assert!(matches!(
        empty_grammar.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_and_validates_namespace_tool() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use namespaced tools")
        .tools([ResponseNamespaceTool::new("crm", "CRM tools")
            .tool(ResponseCustomTool::new("lookup_account"))])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use namespaced tools",
            "tools": [
                {
                    "type": "namespace",
                    "name": "crm",
                    "description": "CRM tools",
                    "tools": [
                        {
                            "type": "custom",
                            "name": "lookup_account"
                        }
                    ]
                }
            ]
        })
    );

    let empty_tools = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use namespaced tools")
        .tools([ResponseNamespaceTool::new("crm", "CRM tools")])
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_tools.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let unsupported_nested_tool = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use namespaced tools")
        .tools([ResponseNamespaceTool::new("crm", "CRM tools")
            .tool(ResponseFileSearchTool::new(["vs_123"]))])
        .build()
        .unwrap_err();
    assert!(matches!(
        unsupported_nested_tool.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_and_validates_tool_search_tool() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Find deferred tools")
        .tools([ResponseToolSearchTool::client()
            .description("Search client-provided tools")
            .parameters(json!({"type": "object"}))])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Find deferred tools",
            "tools": [
                {
                    "type": "tool_search",
                    "execution": "client",
                    "description": "Search client-provided tools",
                    "parameters": {"type": "object"}
                }
            ]
        })
    );

    assert_eq!(
        serde_json::to_value(ResponseToolSearchTool::server()).unwrap(),
        json!({
            "type": "tool_search",
            "execution": "server"
        })
    );

    let invalid_execution = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Find deferred tools")
        .tools([json!({
            "type": "tool_search",
            "execution": "remote"
        })])
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_execution.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    assert_eq!(
        serde_json::to_value(ResponseToolSearchExecution::Client).unwrap(),
        json!("client")
    );
}

#[test]
fn response_create_builder_serializes_and_validates_shell_tool() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Run commands")
        .tools([
            ResponseShellTool::local(),
            ResponseShellTool::container_reference("cntr_123"),
            ResponseShellTool::container_auto(),
        ])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Run commands",
            "tools": [
                {
                    "type": "shell",
                    "environment": {"type": "local"}
                },
                {
                    "type": "shell",
                    "environment": {
                        "type": "container_reference",
                        "container_id": "cntr_123"
                    }
                },
                {
                    "type": "shell",
                    "environment": {"type": "container_auto"}
                }
            ]
        })
    );

    let empty_container_id = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Run commands")
        .tools([ResponseShellTool::container_reference(" ")])
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_container_id.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_and_validates_web_search_tools() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Search the web")
        .tools([
            ResponseWebSearchTool::web_search()
                .search_context_size(ResponseWebSearchContextSize::High)
                .filters(json!({
                    "allowed_domains": ["example.com", "docs.example.com"]
                }))
                .user_location(json!({
                    "type": "approximate",
                    "country": "US",
                    "city": "New York"
                })),
            ResponseWebSearchTool::web_search_preview()
                .search_context_size(ResponseWebSearchContextSize::Low)
                .search_content_types(["webpage", "news"]),
        ])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Search the web",
            "tools": [
                {
                    "type": "web_search",
                    "search_context_size": "high",
                    "filters": {
                        "allowed_domains": ["example.com", "docs.example.com"]
                    },
                    "user_location": {
                        "type": "approximate",
                        "country": "US",
                        "city": "New York"
                    }
                },
                {
                    "type": "web_search_preview",
                    "search_context_size": "low",
                    "search_content_types": ["webpage", "news"]
                }
            ]
        })
    );

    let null_filters = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Search the web")
        .tools([ResponseWebSearchTool::web_search().filters(json!(null))])
        .build()
        .unwrap_err();
    assert!(matches!(
        null_filters.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_content_type = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Search the web")
        .tools([ResponseWebSearchTool::web_search_preview().search_content_types([""])])
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_content_type.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_and_validates_code_interpreter_tool() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Run Python over uploaded files")
        .tools([
            ResponseCodeInterpreterTool::container_id("cntr_123"),
            ResponseCodeInterpreterTool::auto()
                .file_ids(["file_123", "file_456"])
                .memory_limit(ResponseCodeInterpreterMemoryLimit::FourGigabytes)
                .network_policy(json!({ "type": "disabled" })),
        ])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Run Python over uploaded files",
            "tools": [
                {
                    "type": "code_interpreter",
                    "container": "cntr_123"
                },
                {
                    "type": "code_interpreter",
                    "container": {
                        "type": "auto",
                        "file_ids": ["file_123", "file_456"],
                        "memory_limit": "4g",
                        "network_policy": {
                            "type": "disabled"
                        }
                    }
                }
            ]
        })
    );

    let missing_container = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Run Python")
        .tools([json!({ "type": "code_interpreter" })])
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_container.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_container_id = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Run Python")
        .tools([ResponseCodeInterpreterTool::container_id(" ")])
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_container_id.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let blank_file_id = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Run Python")
        .tools([ResponseCodeInterpreterTool::auto().file_ids([""])])
        .build()
        .unwrap_err();
    assert!(matches!(
        blank_file_id.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let too_many_file_ids = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Run Python")
        .tools([ResponseCodeInterpreterTool::auto()
            .file_ids((0..51).map(|index| format!("file_{index}")))])
        .build()
        .unwrap_err();
    assert!(matches!(
        too_many_file_ids.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_network_policy = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Run Python")
        .tools([ResponseCodeInterpreterTool::auto().network_policy(json!(null))])
        .build()
        .unwrap_err();
    assert!(matches!(
        null_network_policy.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_and_validates_image_generation_tool() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Create product imagery")
        .tools([ResponseImageGenerationTool::new()
            .model("gpt-image-1.5")
            .quality(ResponseImageGenerationQuality::High)
            .size("1024x1536")
            .output_format(ResponseImageGenerationOutputFormat::Webp)
            .output_compression(80)
            .moderation(ResponseImageGenerationModeration::Low)
            .background(ResponseImageGenerationBackground::Transparent)
            .input_fidelity(ResponseImageGenerationInputFidelity::High)
            .input_image_mask(ResponseImageGenerationMask::file_id("file_mask"))
            .partial_images(3)
            .action(ResponseImageGenerationAction::Edit)])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Create product imagery",
            "tools": [
                {
                    "type": "image_generation",
                    "model": "gpt-image-1.5",
                    "quality": "high",
                    "size": "1024x1536",
                    "output_format": "webp",
                    "output_compression": 80,
                    "moderation": "low",
                    "background": "transparent",
                    "input_fidelity": "high",
                    "input_image_mask": {
                        "file_id": "file_mask"
                    },
                    "partial_images": 3,
                    "action": "edit"
                }
            ]
        })
    );

    let empty_model = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Create product imagery")
        .tools([ResponseImageGenerationTool::new().model(" ")])
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_model.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let too_much_compression = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Create product imagery")
        .tools([ResponseImageGenerationTool::new().output_compression(101)])
        .build()
        .unwrap_err();
    assert!(matches!(
        too_much_compression.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let too_many_partial_images = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Create product imagery")
        .tools([ResponseImageGenerationTool::new().partial_images(4)])
        .build()
        .unwrap_err();
    assert!(matches!(
        too_many_partial_images.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_mask_file = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Create product imagery")
        .tools([ResponseImageGenerationTool::new()
            .input_image_mask(ResponseImageGenerationMask::file_id(""))])
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_mask_file.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let invalid_raw_mask = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Create product imagery")
        .tools([json!({
            "type": "image_generation",
            "input_image_mask": {
                "image_url": "data:image/png;base64,abc",
                "file_id": "file_mask"
            }
        })])
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_raw_mask.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_and_validates_mcp_tool() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use remote tools")
        .tools([
            ResponseMcpTool::server_url("deepwiki", "https://mcp.deepwiki.com/mcp")
                .server_description("DeepWiki documentation")
                .header("x-api-key", "secret")
                .allowed_tools(["search", "read"])
                .require_approval(ResponseMcpRequireApproval::Mode(
                    ResponseMcpApprovalMode::Never,
                ))
                .defer_loading(false),
            ResponseMcpTool::connector("drive", ResponseMcpConnector::GoogleDrive)
                .authorization("oauth-token")
                .allowed_tool_filter(
                    ResponseMcpToolFilter::new()
                        .tool_names(["search_drive"])
                        .read_only(true),
                )
                .require_approval(ResponseMcpRequireApproval::Filter(
                    ResponseMcpApprovalFilter::new()
                        .always(ResponseMcpToolFilter::new().read_only(false)),
                )),
        ])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use remote tools",
            "tools": [
                {
                    "type": "mcp",
                    "server_label": "deepwiki",
                    "server_url": "https://mcp.deepwiki.com/mcp",
                    "server_description": "DeepWiki documentation",
                    "headers": {
                        "x-api-key": "secret"
                    },
                    "allowed_tools": ["search", "read"],
                    "require_approval": "never",
                    "defer_loading": false
                },
                {
                    "type": "mcp",
                    "server_label": "drive",
                    "connector_id": "connector_googledrive",
                    "authorization": "oauth-token",
                    "allowed_tools": {
                        "tool_names": ["search_drive"],
                        "read_only": true
                    },
                    "require_approval": {
                        "always": {
                            "read_only": false
                        }
                    }
                }
            ]
        })
    );

    let empty_label = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use remote tools")
        .tools([ResponseMcpTool::server_url(" ", "https://mcp.example.com")])
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_label.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_server = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use remote tools")
        .tools([json!({
            "type": "mcp",
            "server_label": "deepwiki"
        })])
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_server.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let conflicting_server = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use remote tools")
        .tools([json!({
            "type": "mcp",
            "server_label": "deepwiki",
            "server_url": "https://mcp.deepwiki.com/mcp",
            "connector_id": "connector_googledrive"
        })])
        .build()
        .unwrap_err();
    assert!(matches!(
        conflicting_server.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let blank_allowed_tool = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use remote tools")
        .tools([
            ResponseMcpTool::server_url("deepwiki", "https://mcp.example.com").allowed_tools([""]),
        ])
        .build()
        .unwrap_err();
    assert!(matches!(
        blank_allowed_tool.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let invalid_approval = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use remote tools")
        .tools([json!({
            "type": "mcp",
            "server_label": "deepwiki",
            "server_url": "https://mcp.deepwiki.com/mcp",
            "require_approval": "sometimes"
        })])
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_approval.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_create_builder_serializes_tool_choice_mode() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Choose whether to use tools")
        .tool_choice(ResponseToolChoice::Auto)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Choose whether to use tools",
            "tool_choice": "auto"
        })
    );
}

#[test]
fn response_create_builder_serializes_hosted_tool_choice() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use web search")
        .tool_choice(ResponseToolChoice::hosted_tool(
            ResponseHostedToolChoice::WebSearchPreview,
        ))
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use web search",
            "tool_choice": {
                "type": "web_search_preview"
            }
        })
    );
}

#[test]
fn response_create_builder_serializes_function_tool_choice() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use a function")
        .tool_choice(ResponseToolChoice::function("get_weather"))
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use a function",
            "tool_choice": {
                "type": "function",
                "name": "get_weather"
            }
        })
    );
}

#[test]
fn response_create_builder_serializes_custom_tool_choice() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use a custom tool")
        .tool_choice(ResponseToolChoice::custom("search_database"))
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use a custom tool",
            "tool_choice": {
                "type": "custom",
                "name": "search_database"
            }
        })
    );
}

#[test]
fn response_create_builder_serializes_mcp_tool_choice() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use remote MCP")
        .tool_choice(ResponseToolChoice::mcp_tool("deepwiki", "search"))
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use remote MCP",
            "tool_choice": {
                "type": "mcp",
                "server_label": "deepwiki",
                "name": "search"
            }
        })
    );
}

#[test]
fn response_create_builder_serializes_apply_patch_tool_choice() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Update files")
        .tool_choice(ResponseToolChoice::ApplyPatch)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Update files",
            "tool_choice": {
                "type": "apply_patch"
            }
        })
    );
}

#[test]
fn response_create_builder_serializes_shell_tool_choice() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Run a command")
        .tool_choice(ResponseToolChoice::Shell)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Run a command",
            "tool_choice": {
                "type": "shell"
            }
        })
    );
}

#[test]
fn response_create_builder_serializes_allowed_tools_choice() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use one allowed tool")
        .tool_choice(ResponseToolChoice::allowed_tools(
            ResponseAllowedToolsMode::Required,
            [
                json!({ "type": "function", "name": "get_weather" }),
                json!({ "type": "image_generation" }),
            ],
        ))
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use one allowed tool",
            "tool_choice": {
                "type": "allowed_tools",
                "mode": "required",
                "tools": [
                    { "type": "function", "name": "get_weather" },
                    { "type": "image_generation" }
                ]
            }
        })
    );

    let null_tool = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use one allowed tool")
        .tool_choice(ResponseToolChoice::allowed_tools(
            ResponseAllowedToolsMode::Auto,
            [json!(null)],
        ))
        .build()
        .unwrap_err();
    assert!(matches!(null_tool.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn response_create_builder_serializes_and_validates_prompt_cache_key() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Cache similar prompts")
        .prompt_cache_key("support-faq")
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Cache similar prompts",
            "prompt_cache_key": "support-faq"
        })
    );

    let empty_key = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Cache similar prompts")
        .prompt_cache_key(" ")
        .build()
        .unwrap_err();
    assert!(matches!(empty_key.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn response_create_builder_serializes_prompt_cache_retention() {
    let extended = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Cache this prefix")
        .prompt_cache_retention(ResponsePromptCacheRetention::TwentyFourHours)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(extended).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Cache this prefix",
            "prompt_cache_retention": "24h"
        })
    );

    let in_memory = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Cache this prefix briefly")
        .prompt_cache_retention(ResponsePromptCacheRetention::InMemory)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(in_memory).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Cache this prefix briefly",
            "prompt_cache_retention": "in_memory"
        })
    );
}

#[test]
fn response_create_builder_serializes_and_validates_safety_identifier() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Apply safety bucketing")
        .safety_identifier("safe-user-hash")
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Apply safety bucketing",
            "safety_identifier": "safe-user-hash"
        })
    );

    let too_long = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Apply safety bucketing")
        .safety_identifier("a".repeat(65))
        .build()
        .unwrap_err();
    assert!(matches!(too_long.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn response_create_builder_serializes_include_values() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Return cited answer")
        .include([
            ResponseInclude::WebSearchCallActionSources,
            ResponseInclude::MessageOutputTextLogprobs,
        ])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Return cited answer",
            "include": [
                "web_search_call.action.sources",
                "message.output_text.logprobs"
            ]
        })
    );
}

#[test]
fn response_create_builder_serializes_service_tier() {
    let request = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .input("Use priority processing")
        .service_tier(ResponseServiceTier::Priority)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Use priority processing",
            "service_tier": "priority"
        })
    );
}

#[test]
fn webhook_verifier_accepts_standard_webhooks_signature_and_parses_payload() {
    let verifier = WebhookVerifier::new("whsec_test_secret").unwrap();
    let body = br#"{"id":"evt_abc123","type":"response.completed"}"#;
    let headers = HeaderMap::from([
        ("webhook-id", "msg_abc123"),
        ("webhook-timestamp", "1700000000"),
        (
            "webhook-signature",
            "v1,lAguqrc3WlfGhFKrOb5K9SE9uOUfbwHhKvh3xLISNE4=",
        ),
    ]);

    verifier.verify(&headers, body).unwrap();
    let event: serde_json::Value = verifier.parse(&headers, body).unwrap();

    assert_eq!(event["id"], "evt_abc123");
    assert_eq!(event["type"], "response.completed");
    let debug = format!("{verifier:?}");
    assert!(!debug.contains("whsec_test_secret"));
    assert!(debug.contains("<redacted>"));
}

#[test]
fn webhook_verifier_rejects_missing_or_wrong_signature_without_leaking_secret() {
    let verifier = WebhookVerifier::new("whsec_test_secret").unwrap();
    let body = br#"{"id":"evt_abc123"}"#;
    let missing = HeaderMap::from([("webhook-id", "msg_abc123")]);

    let missing_error = verifier.verify(&missing, body).unwrap_err();
    assert!(matches!(
        missing_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let bad = HeaderMap::from([
        ("webhook-id", "msg_abc123"),
        ("webhook-timestamp", "1700000000"),
        ("webhook-signature", "v1,wrong"),
    ]);
    let bad_error = verifier.verify(&bad, body).unwrap_err();
    assert!(matches!(bad_error.kind(), ErrorKind::InvalidConfig { .. }));
    let debug = format!("{bad_error:?}");
    assert!(!debug.contains("whsec_test_secret"));
}

#[test]
fn models_list_gets_v1_models() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_models")],
        json!({
            "object": "list",
            "data": [
                {
                    "id": "gpt-5.1",
                    "object": "model",
                    "created": 1686935002,
                    "owned_by": "openai"
                }
            ]
        }),
    );
    let client = client_with(mock.clone());

    let page: ModelsPage = block_on(client.models().list()).unwrap();

    assert_eq!(page.object, "list");
    assert_eq!(page.request_id().unwrap().as_str(), "req_models");
    assert_eq!(page.data.len(), 1);
    assert_eq!(page.data[0].id, "gpt-5.1");
    assert_eq!(page.data[0].object, "model");
    assert_eq!(page.data[0].created, 1686935002);
    assert_eq!(page.data[0].owned_by, "openai");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/models");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    assert!(request.body().is_none());
}

#[test]
fn models_retrieve_gets_v1_models_by_id() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_model")],
        json!({
            "id": "gpt-5.1",
            "object": "model",
            "created": 1686935002,
            "owned_by": "openai"
        }),
    );
    let client = client_with(mock.clone());

    let model: Model = block_on(client.models().retrieve("gpt-5.1")).unwrap();

    assert_eq!(model.id, "gpt-5.1");
    assert_eq!(model.object, "model");
    assert_eq!(model.created, 1686935002);
    assert_eq!(model.owned_by, "openai");
    assert_eq!(model.request_id().unwrap().as_str(), "req_model");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/models/gpt-5.1");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    assert!(request.body().is_none());
}

#[test]
fn videos_retrieve_gets_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_video")],
        json!({
            "id": "video_123",
            "object": "video",
            "model": "sora-2",
            "status": "completed",
            "progress": 100,
            "created_at": 1767225600,
            "completed_at": 1767225660,
            "expires_at": 1769817600,
            "prompt": "A calico cat playing a piano on stage",
            "size": "1280x720",
            "seconds": "4",
            "remixed_from_video_id": null,
            "error": null
        }),
    );
    let client = client_with(mock.clone());

    let video: Video = block_on(client.videos().retrieve("video_123")).unwrap();

    assert_eq!(video.id, "video_123");
    assert_eq!(video.object, "video");
    assert_eq!(video.model, "sora-2");
    assert_eq!(video.status, "completed");
    assert_eq!(video.progress, 100);
    assert_eq!(video.created_at, 1767225600);
    assert_eq!(video.completed_at, Some(1767225660));
    assert_eq!(video.expires_at, Some(1769817600));
    assert_eq!(
        video.prompt.as_deref(),
        Some("A calico cat playing a piano on stage")
    );
    assert_eq!(video.size, "1280x720");
    assert_eq!(video.seconds, "4");
    assert_eq!(video.remixed_from_video_id, None);
    assert!(video.error.is_none());
    assert_eq!(video.request_id().unwrap().as_str(), "req_video");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/videos/video_123");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    assert!(request.body().is_none());

    let error = block_on(client.videos().retrieve("")).unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn videos_list_gets_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_videos")],
        json!({
            "object": "list",
            "data": [
                video_json("video_123")
            ],
            "first_id": "video_123",
            "last_id": "video_123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: VideoPage = block_on(client.videos().list()).unwrap();

    assert_eq!(page.object, "list");
    assert_eq!(page.data.len(), 1);
    assert_eq!(page.data[0].id, "video_123");
    assert_eq!(page.first_id.as_deref(), Some("video_123"));
    assert_eq!(page.last_id.as_deref(), Some("video_123"));
    assert!(!page.has_more);
    assert_eq!(page.request_id().unwrap().as_str(), "req_videos");
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/videos");
    assert!(request.body().is_none());
}

#[test]
fn videos_create_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_video_create")],
        json!({
            "id": "video_new_123",
            "object": "video",
            "model": "sora-2",
            "status": "queued",
            "progress": 0,
            "created_at": 1767225600,
            "completed_at": null,
            "expires_at": null,
            "prompt": "A calico cat playing a piano on stage",
            "size": "1280x720",
            "seconds": "8",
            "remixed_from_video_id": null,
            "error": null
        }),
    );
    let client = client_with(mock.clone());

    let request = CreateVideoRequest::builder()
        .prompt("A calico cat playing a piano on stage")
        .model("sora-2")
        .seconds("8")
        .size("1280x720")
        .build()
        .unwrap();
    let video: Video = block_on(client.videos().create(request)).unwrap();

    assert_eq!(video.id, "video_new_123");
    assert_eq!(video.status, "queued");
    assert_eq!(video.request_id().unwrap().as_str(), "req_video_create");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/videos");
    assert_eq!(request.header("content-type"), Some("application/json"));
    let body: serde_json::Value = serde_json::from_slice(&collect_request_body(request)).unwrap();
    assert_eq!(
        body,
        json!({
            "prompt": "A calico cat playing a piano on stage",
            "model": "sora-2",
            "seconds": "8",
            "size": "1280x720"
        })
    );

    let missing_prompt = CreateVideoRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_prompt.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_prompt = CreateVideoRequest::builder()
        .prompt(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_prompt.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

fn video_json(id: &str) -> serde_json::Value {
    json!({
        "id": id,
        "object": "video",
        "model": "sora-2",
        "status": "completed",
        "progress": 100,
        "created_at": 1767225600,
        "completed_at": 1767225660,
        "expires_at": 1769817600,
        "prompt": "A calico cat playing a piano on stage",
        "size": "1280x720",
        "seconds": "4",
        "remixed_from_video_id": null,
        "error": null
    })
}

#[test]
fn videos_content_gets_documented_path_and_streams_body() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("x-request-id", "req_video_thumbnail")],
        Bytes::from_static(b"webp-bytes"),
    );
    mock.push_bytes(
        200,
        &[("x-request-id", "req_video_content")],
        Bytes::from_static(b"mp4-bytes"),
    );
    let client = client_with(mock.clone());

    let content: VideoContent = block_on(client.videos().content("video_123", None)).unwrap();
    assert_eq!(content.request_id().unwrap().as_str(), "req_video_content");
    assert_eq!(
        &collect_body_stream(content.into_stream())[..],
        b"mp4-bytes"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/videos/video_123/content");
    assert!(request.body().is_none());

    let thumbnail: VideoContent = block_on(
        client
            .videos()
            .content("video_123", Some(VideoContentVariant::Thumbnail)),
    )
    .unwrap();
    assert_eq!(
        thumbnail.request_id().unwrap().as_str(),
        "req_video_thumbnail"
    );
    assert_eq!(
        &collect_body_stream(thumbnail.into_stream())[..],
        b"webp-bytes"
    );
    let thumbnail_request = mock.first_request();
    assert_eq!(thumbnail_request.method(), HttpMethod::Get);
    assert_eq!(
        thumbnail_request.path(),
        "/v1/videos/video_123/content?variant=thumbnail"
    );
    assert!(thumbnail_request.body().is_none());

    let error = match block_on(client.videos().content("", None)) {
        Ok(_) => panic!("empty video_id should be rejected"),
        Err(error) => error,
    };
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn videos_delete_uses_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_video_delete")],
        json!({
            "object": "video.deleted",
            "deleted": true,
            "id": "video_123"
        }),
    );
    let client = client_with(mock.clone());

    let deletion: VideoDeletion = block_on(client.videos().delete("video_123")).unwrap();

    assert_eq!(deletion.object, "video.deleted");
    assert!(deletion.deleted);
    assert_eq!(deletion.id, "video_123");
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_video_delete");
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Delete);
    assert_eq!(request.path(), "/v1/videos/video_123");
    assert!(request.body().is_none());

    let error = block_on(client.videos().delete("")).unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn videos_remix_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(200, &[("x-request-id", "req_video_remix")], {
        let mut video = video_json("video_remix_123");
        video["remixed_from_video_id"] = json!("video_123");
        video
    });
    let client = client_with(mock.clone());

    let request = CreateVideoRemixRequest::builder()
        .prompt("Extend the scene with the cat taking a bow to the cheering audience")
        .build()
        .unwrap();
    let video: Video = block_on(client.videos().remix("video_123", request)).unwrap();

    assert_eq!(video.id, "video_remix_123");
    assert_eq!(video.remixed_from_video_id.as_deref(), Some("video_123"));
    assert_eq!(video.request_id().unwrap().as_str(), "req_video_remix");
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/videos/video_123/remix");
    assert_eq!(request.header("content-type"), Some("application/json"));
    let body: serde_json::Value = serde_json::from_slice(&collect_request_body(request)).unwrap();
    assert_eq!(
        body,
        json!({
            "prompt": "Extend the scene with the cat taking a bow to the cheering audience"
        })
    );

    let missing_prompt = CreateVideoRemixRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_prompt.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_prompt = CreateVideoRemixRequest::builder()
        .prompt(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_prompt.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let missing_video = match block_on(
        client.videos().remix(
            "",
            CreateVideoRemixRequest::builder()
                .prompt("x")
                .build()
                .unwrap(),
        ),
    ) {
        Ok(_) => panic!("empty video_id should be rejected"),
        Err(error) => error,
    };
    assert!(matches!(
        missing_video.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn videos_edit_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(200, &[("x-request-id", "req_video_edit")], {
        let mut video = video_json("video_edit_123");
        video["prompt"] = json!("Make the cat bow to the audience");
        video
    });
    let client = client_with(mock.clone());

    let request = CreateVideoEditRequest::builder()
        .video_id("video_123")
        .prompt("Make the cat bow to the audience")
        .build()
        .unwrap();
    let video: Video = block_on(client.videos().edit(request)).unwrap();

    assert_eq!(video.id, "video_edit_123");
    assert_eq!(video.request_id().unwrap().as_str(), "req_video_edit");
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/videos/edits");
    assert_eq!(request.header("content-type"), Some("application/json"));
    let body: serde_json::Value = serde_json::from_slice(&collect_request_body(request)).unwrap();
    assert_eq!(
        body,
        json!({
            "video": {
                "id": "video_123"
            },
            "prompt": "Make the cat bow to the audience"
        })
    );

    let missing_video = CreateVideoEditRequest::builder()
        .prompt("x")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_video.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_video = CreateVideoEditRequest::builder()
        .video_id(" ")
        .prompt("x")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_video.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let missing_prompt = CreateVideoEditRequest::builder()
        .video_id("video_123")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_prompt.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_prompt = CreateVideoEditRequest::builder()
        .video_id("video_123")
        .prompt(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_prompt.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn videos_extend_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(200, &[("x-request-id", "req_video_extend")], {
        let mut video = video_json("video_extend_123");
        video["prompt"] = json!("Continue the scene with the cat taking a bow");
        video["seconds"] = json!("12");
        video
    });
    let client = client_with(mock.clone());

    let request = CreateVideoExtensionRequest::builder()
        .video_id("video_123")
        .prompt("Continue the scene with the cat taking a bow")
        .seconds("12")
        .build()
        .unwrap();
    let video: Video = block_on(client.videos().extend(request)).unwrap();

    assert_eq!(video.id, "video_extend_123");
    assert_eq!(video.seconds, "12");
    assert_eq!(video.request_id().unwrap().as_str(), "req_video_extend");
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/videos/extensions");
    assert_eq!(request.header("content-type"), Some("application/json"));
    let body: serde_json::Value = serde_json::from_slice(&collect_request_body(request)).unwrap();
    assert_eq!(
        body,
        json!({
            "video": {
                "id": "video_123"
            },
            "prompt": "Continue the scene with the cat taking a bow",
            "seconds": "12"
        })
    );

    let missing_video = CreateVideoExtensionRequest::builder()
        .prompt("x")
        .seconds("4")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_video.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let missing_prompt = CreateVideoExtensionRequest::builder()
        .video_id("video_123")
        .seconds("4")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_prompt.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let missing_seconds = CreateVideoExtensionRequest::builder()
        .video_id("video_123")
        .prompt("x")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_seconds.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_seconds = CreateVideoExtensionRequest::builder()
        .video_id("video_123")
        .prompt("x")
        .seconds(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_seconds.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn video_characters_create_posts_multipart_video_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_video_character_create")],
        json!({
            "id": "char_123",
            "name": "Pianist cat",
            "created_at": 1767225600
        }),
    );
    let client = client_with(mock.clone());

    let request = CreateVideoCharacterRequest::builder()
        .name("Pianist cat")
        .video(
            VideoUpload::from_bytes("pianist-cat.mp4", Bytes::from_static(b"video-bytes"))
                .unwrap()
                .content_type("video/mp4")
                .unwrap(),
        )
        .build()
        .unwrap();
    let character: VideoCharacter = block_on(client.videos().characters().create(request)).unwrap();

    assert_eq!(character.id.as_deref(), Some("char_123"));
    assert_eq!(character.name.as_deref(), Some("Pianist cat"));
    assert_eq!(character.created_at, 1767225600);
    assert_eq!(
        character.request_id().unwrap().as_str(),
        "req_video_character_create"
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/videos/characters");
    let content_type = request.header("content-type").unwrap();
    assert!(content_type.starts_with("multipart/form-data; boundary="));

    let body = collect_request_body(request);
    let body_text = String::from_utf8_lossy(&body);
    assert!(body_text.contains("Content-Disposition: form-data; name=\"name\""));
    assert!(body_text.contains("Pianist cat"));
    assert!(body_text
        .contains("Content-Disposition: form-data; name=\"video\"; filename=\"pianist-cat.mp4\""));
    assert!(body_text.contains("Content-Type: video/mp4"));
    assert!(body
        .windows(b"video-bytes".len())
        .any(|window| window == b"video-bytes"));

    let missing_name = CreateVideoCharacterRequest::builder()
        .video(VideoUpload::from_bytes("pianist-cat.mp4", Bytes::from_static(b"video")).unwrap())
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_name.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let missing_video = CreateVideoCharacterRequest::builder()
        .name("Pianist cat")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_video.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_name = CreateVideoCharacterRequest::builder()
        .name(" ")
        .video(VideoUpload::from_bytes("pianist-cat.mp4", Bytes::from_static(b"video")).unwrap())
        .build()
        .unwrap_err();
    assert!(matches!(empty_name.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn video_characters_retrieve_gets_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_video_character")],
        json!({
            "id": "char_123",
            "name": "Pianist cat",
            "created_at": 1767225600
        }),
    );
    let client = client_with(mock.clone());

    let character: VideoCharacter =
        block_on(client.videos().characters().retrieve("char_123")).unwrap();

    assert_eq!(character.id.as_deref(), Some("char_123"));
    assert_eq!(character.name.as_deref(), Some("Pianist cat"));
    assert_eq!(character.created_at, 1767225600);
    assert_eq!(
        character.request_id().unwrap().as_str(),
        "req_video_character"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/videos/characters/char_123");
    assert!(request.body().is_none());

    let error = block_on(client.videos().characters().retrieve("")).unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn chatkit_sessions_cancel_uses_beta_header_and_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_chatkit_cancel")],
        json!({
            "id": "cksess_123",
            "object": "chatkit.session",
            "expires_at": 1767226500,
            "client_secret": "ek_token_123",
            "workflow": {
                "id": "workflow_alpha",
                "version": "1"
            },
            "user": "user_789",
            "rate_limits": {
                "max_requests_per_1_minute": 30
            },
            "max_requests_per_1_minute": 30,
            "status": "cancelled",
            "chatkit_configuration": {
                "automatic_thread_titling": {
                    "enabled": true
                },
                "file_upload": {
                    "enabled": true,
                    "max_file_size": 16,
                    "max_files": 20
                },
                "history": {
                    "enabled": true,
                    "recent_threads": 10
                }
            }
        }),
    );
    let client = client_with(mock.clone());

    let session: ChatKitSession =
        block_on(client.chatkit().sessions().cancel("cksess_123")).unwrap();

    assert_eq!(session.id, "cksess_123");
    assert_eq!(session.object, "chatkit.session");
    assert_eq!(session.status, "cancelled");
    assert_eq!(session.workflow.id, "workflow_alpha");
    assert_eq!(session.user, "user_789");
    assert_eq!(session.request_id().unwrap().as_str(), "req_chatkit_cancel");
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/chatkit/sessions/cksess_123/cancel");
    assert_eq!(request.header("openai-beta"), Some("chatkit_beta=v1"));
    assert!(request.body().is_none());

    let error = block_on(client.chatkit().sessions().cancel("")).unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn chatkit_sessions_create_posts_json_with_beta_header() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_chatkit_create")],
        json!({
            "id": "cksess_123",
            "object": "chatkit.session",
            "expires_at": 1767226500,
            "client_secret": "ek_token_123",
            "workflow": {
                "id": "workflow_alpha",
                "version": "1"
            },
            "user": "user_789",
            "rate_limits": {
                "max_requests_per_1_minute": 60
            },
            "max_requests_per_1_minute": 60,
            "status": "active",
            "chatkit_configuration": {
                "history": {
                    "enabled": true
                }
            }
        }),
    );
    let client = client_with(mock.clone());

    let request = CreateChatKitSessionRequest::builder()
        .workflow(ChatKitWorkflowParam::new("workflow_alpha").version("2024-10-01"))
        .user("user_789")
        .expires_after(ChatKitSessionExpiration::created_at(600))
        .rate_limits(ChatKitSessionRateLimitOverrides::new().max_requests_per_1_minute(60))
        .chatkit_configuration(json!({
            "history": {
                "enabled": true
            }
        }))
        .build()
        .unwrap();
    let session: ChatKitSession = block_on(client.chatkit().sessions().create(request)).unwrap();

    assert_eq!(session.id, "cksess_123");
    assert_eq!(session.status, "active");
    assert_eq!(session.request_id().unwrap().as_str(), "req_chatkit_create");
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/chatkit/sessions");
    assert_eq!(request.header("openai-beta"), Some("chatkit_beta=v1"));
    assert_eq!(request.header("content-type"), Some("application/json"));
    let body: serde_json::Value = serde_json::from_slice(&collect_request_body(request)).unwrap();
    assert_eq!(
        body,
        json!({
            "workflow": {
                "id": "workflow_alpha",
                "version": "2024-10-01"
            },
            "user": "user_789",
            "expires_after": {
                "anchor": "created_at",
                "seconds": 600
            },
            "rate_limits": {
                "max_requests_per_1_minute": 60
            },
            "chatkit_configuration": {
                "history": {
                    "enabled": true
                }
            }
        })
    );

    let missing_workflow = CreateChatKitSessionRequest::builder()
        .user("user_789")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_workflow.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_user = CreateChatKitSessionRequest::builder()
        .workflow(ChatKitWorkflowParam::new("workflow_alpha"))
        .user(" ")
        .build()
        .unwrap_err();
    assert!(matches!(empty_user.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn chatkit_threads_retrieve_gets_documented_path_with_beta_header() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_chatkit_thread")],
        json!({
            "id": "cthr_abc123",
            "object": "chatkit.thread",
            "created_at": 1712345600,
            "title": "Customer escalation",
            "status": {
                "type": "active"
            },
            "user": "user_456"
        }),
    );
    let client = client_with(mock.clone());

    let thread: ChatKitThread =
        block_on(client.chatkit().threads().retrieve("cthr_abc123")).unwrap();

    assert_eq!(thread.id, "cthr_abc123");
    assert_eq!(thread.object, "chatkit.thread");
    assert_eq!(thread.created_at, 1712345600);
    assert_eq!(thread.title.as_deref(), Some("Customer escalation"));
    assert_eq!(thread.status["type"], "active");
    assert_eq!(thread.user, "user_456");
    assert_eq!(thread.request_id().unwrap().as_str(), "req_chatkit_thread");
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/chatkit/threads/cthr_abc123");
    assert_eq!(request.header("openai-beta"), Some("chatkit_beta=v1"));
    assert!(request.body().is_none());

    let error = block_on(client.chatkit().threads().retrieve("")).unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn chatkit_threads_delete_uses_documented_path_with_beta_header() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_chatkit_thread_delete")],
        json!({
            "id": "cthr_abc123",
            "object": "chatkit.thread.deleted",
            "deleted": true
        }),
    );
    let client = client_with(mock.clone());

    let deletion: ChatKitThreadDeletion =
        block_on(client.chatkit().threads().delete("cthr_abc123")).unwrap();

    assert_eq!(deletion.id, "cthr_abc123");
    assert_eq!(deletion.object, "chatkit.thread.deleted");
    assert!(deletion.deleted);
    assert_eq!(
        deletion.request_id().unwrap().as_str(),
        "req_chatkit_thread_delete"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Delete);
    assert_eq!(request.path(), "/v1/chatkit/threads/cthr_abc123");
    assert_eq!(request.header("openai-beta"), Some("chatkit_beta=v1"));
    assert!(request.body().is_none());

    let error = block_on(client.chatkit().threads().delete("")).unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn chatkit_threads_list_gets_documented_path_with_beta_header() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_chatkit_thread_list")],
        json!({
            "object": "list",
            "data": [
                {
                    "id": "cthr_abc123",
                    "object": "chatkit.thread",
                    "created_at": 1712345600,
                    "title": "Customer escalation",
                    "status": {
                        "type": "active"
                    },
                    "user": "user_456"
                },
                {
                    "id": "cthr_def456",
                    "object": "chatkit.thread",
                    "created_at": 1712345700,
                    "title": null,
                    "status": {
                        "type": "locked",
                        "reason": "handoff"
                    },
                    "user": "user_789"
                }
            ],
            "first_id": "cthr_abc123",
            "last_id": "cthr_def456",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: ChatKitThreadPage = block_on(client.chatkit().threads().list()).unwrap();

    assert_eq!(page.object, "list");
    assert_eq!(page.data.len(), 2);
    assert_eq!(page.data[0].id, "cthr_abc123");
    assert_eq!(page.data[1].status["type"], "locked");
    assert_eq!(page.first_id.as_deref(), Some("cthr_abc123"));
    assert_eq!(page.last_id.as_deref(), Some("cthr_def456"));
    assert!(!page.has_more);
    assert_eq!(
        page.request_id().unwrap().as_str(),
        "req_chatkit_thread_list"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/chatkit/threads");
    assert_eq!(request.header("openai-beta"), Some("chatkit_beta=v1"));
    assert!(request.body().is_none());
}

#[test]
fn chatkit_threads_list_items_gets_documented_path_with_beta_header() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_chatkit_thread_items")],
        json!({
            "object": "list",
            "data": [
                {
                    "id": "cthi_user_001",
                    "object": "chatkit.thread_item",
                    "created_at": 1712345601,
                    "thread_id": "cthr_abc123",
                    "type": "chatkit.user_message",
                    "content": [
                        {
                            "type": "input_text",
                            "text": "I need help debugging an onboarding issue."
                        }
                    ],
                    "attachments": [],
                    "inference_options": null
                },
                {
                    "id": "cthi_assistant_002",
                    "object": "chatkit.thread_item",
                    "created_at": 1712345602,
                    "thread_id": "cthr_abc123",
                    "type": "chatkit.assistant_message",
                    "content": [
                        {
                            "type": "output_text",
                            "text": "Let's start by confirming the workflow version you deployed.",
                            "annotations": []
                        }
                    ]
                }
            ],
            "first_id": "cthi_user_001",
            "last_id": "cthi_assistant_002",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: ChatKitThreadItemPage =
        block_on(client.chatkit().threads().list_items("cthr_abc123")).unwrap();

    assert_eq!(page.object, "list");
    assert_eq!(page.data.len(), 2);
    assert_eq!(page.data[0]["id"], "cthi_user_001");
    assert_eq!(page.data[1]["type"], "chatkit.assistant_message");
    assert_eq!(page.first_id.as_deref(), Some("cthi_user_001"));
    assert_eq!(page.last_id.as_deref(), Some("cthi_assistant_002"));
    assert!(!page.has_more);
    assert_eq!(
        page.request_id().unwrap().as_str(),
        "req_chatkit_thread_items"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/chatkit/threads/cthr_abc123/items");
    assert_eq!(request.header("openai-beta"), Some("chatkit_beta=v1"));
    assert!(request.body().is_none());

    let error = block_on(client.chatkit().threads().list_items("")).unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn models_delete_deletes_fine_tuned_model_by_id() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_model_delete")],
        json!({
            "id": "ft:gpt-5.1:org:custom:abc123",
            "object": "model.deleted",
            "deleted": true
        }),
    );
    let client = client_with(mock.clone());

    let deletion: ModelDeletion =
        block_on(client.models().delete("ft:gpt-5.1:org:custom:abc123")).unwrap();

    assert_eq!(deletion.id, "ft:gpt-5.1:org:custom:abc123");
    assert_eq!(deletion.object, "model.deleted");
    assert!(deletion.deleted);
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_model_delete");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Delete);
    assert_eq!(request.path(), "/v1/models/ft:gpt-5.1:org:custom:abc123");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    assert!(request.body().is_none());
}

#[test]
fn models_retrieve_rejects_empty_model_id() {
    let mock = MockTransport::default();
    let client = client_with(mock);

    let error = block_on(client.models().retrieve("")).unwrap_err();

    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));

    let delete_error = block_on(client.models().delete("")).unwrap_err();
    assert!(matches!(
        delete_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn skills_list_retrieve_and_delete_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_skill_delete")],
        json!({
            "object": "skill.deleted",
            "id": "skill_123",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_skill_retrieve")],
        skill_json("skill_123"),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_skill_list")],
        json!({
            "object": "list",
            "data": [
                skill_json("skill_123")
            ],
            "first_id": "skill_123",
            "last_id": "skill_123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: SkillPage = block_on(client.skills().list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "skill_123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_skill_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/skills");

    let skill: Skill = block_on(client.skills().retrieve("skill_123")).unwrap();
    assert_eq!(skill.id, "skill_123");
    assert_eq!(skill.object, "skill");
    assert_eq!(skill.default_version, "1");
    assert_eq!(skill.request_id().unwrap().as_str(), "req_skill_retrieve");
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(retrieve_request.path(), "/v1/skills/skill_123");

    let deletion: SkillDeletion = block_on(client.skills().delete("skill_123")).unwrap();
    assert_eq!(deletion.id, "skill_123");
    assert_eq!(deletion.object, "skill.deleted");
    assert!(deletion.deleted);
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_skill_delete");
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(delete_request.path(), "/v1/skills/skill_123");

    let retrieve_error = block_on(client.skills().retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn skills_list_with_query_parameters_uses_documented_filters() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_skill_list_filtered")],
        json!({
            "object": "list",
            "data": [
                skill_json("skill_456")
            ],
            "first_id": "skill_456",
            "last_id": "skill_456",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: SkillPage = block_on(
        client.skills().list_with(
            SkillListRequest::builder()
                .limit(50)
                .order(SkillListOrder::Asc)
                .after("skill 123")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(page.data[0].id, "skill_456");
    assert_eq!(
        page.request_id().unwrap().as_str(),
        "req_skill_list_filtered"
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(
        request.path(),
        "/v1/skills?limit=50&order=asc&after=skill%20123"
    );
    assert!(request.body().is_none());

    let zero_limit = SkillListRequest::builder().limit(0).build().unwrap_err();
    assert!(matches!(zero_limit.kind(), ErrorKind::InvalidConfig { .. }));
    let too_large_limit = SkillListRequest::builder().limit(101).build().unwrap_err();
    assert!(matches!(
        too_large_limit.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_after = SkillListRequest::builder().after(" ").build().unwrap_err();
    assert!(matches!(
        empty_after.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn skills_update_posts_default_version_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(200, &[("x-request-id", "req_skill_update")], {
        let mut skill = skill_json("skill_123");
        skill["default_version"] = json!("2");
        skill
    });
    let client = client_with(mock.clone());

    let request = UpdateSkillRequest::builder()
        .default_version("2")
        .build()
        .unwrap();
    let skill: Skill = block_on(client.skills().update("skill_123", request)).unwrap();

    assert_eq!(skill.id, "skill_123");
    assert_eq!(skill.default_version, "2");
    assert_eq!(skill.request_id().unwrap().as_str(), "req_skill_update");
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/skills/skill_123");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "default_version": "2"
        })
    );

    let missing_default = UpdateSkillRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_default.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_default = UpdateSkillRequest::builder()
        .default_version(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_default.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let error = block_on(
        client.skills().update(
            "",
            UpdateSkillRequest::builder()
                .default_version("2")
                .build()
                .unwrap(),
        ),
    )
    .unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn skills_create_posts_multipart_file_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_skill_create")],
        skill_json("skill_created"),
    );
    let client = client_with(mock.clone());

    let request = CreateSkillRequest::builder()
        .file(SkillUpload::from_bytes("skill.zip", Bytes::from_static(b"zip-bytes")).unwrap())
        .build()
        .unwrap();
    let skill: Skill = block_on(client.skills().create(request)).unwrap();

    assert_eq!(skill.id, "skill_created");
    assert_eq!(skill.object, "skill");
    assert_eq!(skill.request_id().unwrap().as_str(), "req_skill_create");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/skills");
    assert!(request
        .header("content-type")
        .unwrap()
        .starts_with("multipart/form-data; boundary=linger-openai-sdk-skill-boundary-"));
    let body = String::from_utf8(collect_request_body(request).to_vec()).unwrap();
    assert!(body.contains("name=\"files\"; filename=\"skill.zip\""));
    assert!(body.contains("Content-Type: application/zip"));
    assert!(body.contains("zip-bytes"));

    let missing_file = CreateSkillRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_file.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn skill_content_gets_documented_path_and_streams_body() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("x-request-id", "req_skill_content")],
        Bytes::from_static(b"zip-bytes"),
    );
    let client = client_with(mock.clone());

    let content: SkillContent = block_on(client.skills().content("skill_123")).unwrap();

    assert_eq!(content.request_id().unwrap().as_str(), "req_skill_content");
    assert_eq!(
        &collect_body_stream(content.into_stream())[..],
        b"zip-bytes"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/skills/skill_123/content");
    assert!(request.body().is_none());

    let error = match block_on(client.skills().content("")) {
        Ok(_) => panic!("empty skill_id should be rejected"),
        Err(error) => error,
    };
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

fn skill_json(id: &str) -> serde_json::Value {
    json!({
        "id": id,
        "object": "skill",
        "name": "Support Skill",
        "description": "Answers support questions.",
        "created_at": 1734220800,
        "default_version": "1",
        "latest_version": "1"
    })
}

#[test]
fn skill_versions_list_and_retrieve_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("x-request-id", "req_skill_version_content")],
        Bytes::from_static(b"version-zip-bytes"),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_skill_version_delete")],
        json!({
            "object": "skill.version.deleted",
            "id": "skillver_123",
            "version": "1",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_skill_version_retrieve")],
        skill_version_json("skillver_123", "skill_123", "1"),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_skill_version_list")],
        json!({
            "object": "list",
            "data": [
                skill_version_json("skillver_123", "skill_123", "1")
            ],
            "first_id": "skillver_123",
            "last_id": "skillver_123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: SkillVersionPage = block_on(client.skills().versions("skill_123").list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "skillver_123");
    assert_eq!(
        page.request_id().unwrap().as_str(),
        "req_skill_version_list"
    );
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/skills/skill_123/versions");

    let version: SkillVersion =
        block_on(client.skills().versions("skill_123").retrieve("1")).unwrap();
    assert_eq!(version.id, "skillver_123");
    assert_eq!(version.object, "skill.version");
    assert_eq!(version.skill_id, "skill_123");
    assert_eq!(version.version, "1");
    assert_eq!(
        version.request_id().unwrap().as_str(),
        "req_skill_version_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(retrieve_request.path(), "/v1/skills/skill_123/versions/1");

    let deletion: SkillVersionDeletion =
        block_on(client.skills().versions("skill_123").delete("1")).unwrap();
    assert_eq!(deletion.id, "skillver_123");
    assert_eq!(deletion.object, "skill.version.deleted");
    assert_eq!(deletion.version, "1");
    assert!(deletion.deleted);
    assert_eq!(
        deletion.request_id().unwrap().as_str(),
        "req_skill_version_delete"
    );
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(delete_request.path(), "/v1/skills/skill_123/versions/1");

    let content: SkillContent =
        block_on(client.skills().versions("skill_123").content("1")).unwrap();
    assert_eq!(
        content.request_id().unwrap().as_str(),
        "req_skill_version_content"
    );
    assert_eq!(
        &collect_body_stream(content.into_stream())[..],
        b"version-zip-bytes"
    );
    let content_request = mock.first_request();
    assert_eq!(content_request.method(), HttpMethod::Get);
    assert_eq!(
        content_request.path(),
        "/v1/skills/skill_123/versions/1/content"
    );
    assert!(content_request.body().is_none());

    let list_error = block_on(client.skills().versions("").list()).unwrap_err();
    assert!(matches!(list_error.kind(), ErrorKind::InvalidConfig { .. }));
    let retrieve_error = block_on(client.skills().versions("skill_123").retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let content_error = match block_on(client.skills().versions("skill_123").content("")) {
        Ok(_) => panic!("empty version should be rejected"),
        Err(error) => error,
    };
    assert!(matches!(
        content_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn skill_versions_list_with_query_parameters_uses_documented_filters() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_skill_version_list_filtered")],
        json!({
            "object": "list",
            "data": [
                skill_version_json("skillver_456", "skill_123", "2")
            ],
            "first_id": "skillver_456",
            "last_id": "skillver_456",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: SkillVersionPage = block_on(
        client.skills().versions("skill_123").list_with(
            SkillVersionListRequest::builder()
                .limit(20)
                .order(SkillVersionListOrder::Desc)
                .after("skillver 123")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(page.data[0].id, "skillver_456");
    assert_eq!(
        page.request_id().unwrap().as_str(),
        "req_skill_version_list_filtered"
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(
        request.path(),
        "/v1/skills/skill_123/versions?limit=20&order=desc&after=skillver%20123"
    );
    assert!(request.body().is_none());

    let zero_limit = SkillVersionListRequest::builder()
        .limit(0)
        .build()
        .unwrap_err();
    assert!(matches!(zero_limit.kind(), ErrorKind::InvalidConfig { .. }));
    let too_large_limit = SkillVersionListRequest::builder()
        .limit(101)
        .build()
        .unwrap_err();
    assert!(matches!(
        too_large_limit.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_after = SkillVersionListRequest::builder()
        .after(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_after.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn skill_versions_create_posts_multipart_file_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_skill_version_create")],
        skill_version_json("skillver_456", "skill_123", "2"),
    );
    let client = client_with(mock.clone());

    let request = CreateSkillVersionRequest::builder()
        .file(SkillUpload::from_bytes("skill.zip", Bytes::from_static(b"zip-bytes")).unwrap())
        .default_version(true)
        .build()
        .unwrap();
    let version: SkillVersion =
        block_on(client.skills().versions("skill_123").create(request)).unwrap();

    assert_eq!(version.id, "skillver_456");
    assert_eq!(version.skill_id, "skill_123");
    assert_eq!(version.version, "2");
    assert_eq!(
        version.request_id().unwrap().as_str(),
        "req_skill_version_create"
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/skills/skill_123/versions");
    assert!(request
        .header("content-type")
        .unwrap()
        .starts_with("multipart/form-data; boundary=linger-openai-sdk-skill-boundary-"));
    let body = String::from_utf8(collect_request_body(request).to_vec()).unwrap();
    assert!(body.contains("name=\"files\"; filename=\"skill.zip\""));
    assert!(body.contains("Content-Type: application/zip"));
    assert!(body.contains("zip-bytes"));
    assert!(body.contains("name=\"default\""));
    assert!(body.contains("\r\ntrue\r\n"));

    let missing_file = CreateSkillVersionRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_file.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_filename = SkillUpload::from_bytes("", Bytes::from_static(b"zip-bytes")).unwrap_err();
    assert!(matches!(
        empty_filename.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let error = block_on(
        client.skills().versions("").create(
            CreateSkillVersionRequest::builder()
                .file(
                    SkillUpload::from_bytes("skill.zip", Bytes::from_static(b"zip-bytes")).unwrap(),
                )
                .build()
                .unwrap(),
        ),
    )
    .unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

fn skill_version_json(id: &str, skill_id: &str, version: &str) -> serde_json::Value {
    json!({
        "object": "skill.version",
        "id": id,
        "skill_id": skill_id,
        "version": version,
        "created_at": 1734220800,
        "name": "Support Skill",
        "description": "Answers support questions."
    })
}

#[test]
fn embeddings_create_posts_json_to_v1_embeddings_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_embeddings")],
        json!({
            "object": "list",
            "model": "text-embedding-3-small",
            "data": [
                {
                    "object": "embedding",
                    "embedding": [0.1, -0.2, 0.3],
                    "index": 0
                }
            ],
            "usage": {
                "prompt_tokens": 8,
                "total_tokens": 8
            }
        }),
    );
    let client = client_with(mock.clone());

    let response: EmbeddingResponse = block_on(
        client.embeddings().create(
            CreateEmbeddingRequest::builder()
                .model("text-embedding-3-small")
                .input("hello")
                .encoding_format(EmbeddingEncodingFormat::Float)
                .dimensions(3)
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(response.object, "list");
    assert_eq!(response.model, "text-embedding-3-small");
    assert_eq!(response.request_id().unwrap().as_str(), "req_embeddings");
    assert_eq!(response.data[0].object, "embedding");
    assert_eq!(response.data[0].embedding, vec![0.1, -0.2, 0.3]);
    assert_eq!(response.data[0].index, 0);
    assert_eq!(response.usage.prompt_tokens, 8);
    assert_eq!(response.usage.total_tokens, 8);

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/embeddings");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "text-embedding-3-small",
            "input": "hello",
            "encoding_format": "float",
            "dimensions": 3
        })
    );
}

#[test]
fn embeddings_create_accepts_multiple_text_inputs() {
    let request = CreateEmbeddingRequest::builder()
        .model("text-embedding-3-small")
        .input(vec!["hello".to_string(), "world".to_string()])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "text-embedding-3-small",
            "input": ["hello", "world"]
        })
    );
}

#[test]
fn embedding_request_builder_rejects_missing_and_empty_required_fields() {
    let missing_input = CreateEmbeddingRequest::builder()
        .model("text-embedding-3-small")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_input.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_input = CreateEmbeddingRequest::builder()
        .model("text-embedding-3-small")
        .input(EmbeddingInput::from(""))
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_input.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn moderations_create_posts_json_to_v1_moderations_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_moderation")],
        json!({
            "id": "modr_123",
            "model": "omni-moderation-latest",
            "results": [
                {
                    "flagged": true,
                    "categories": {
                        "harassment": true,
                        "harassment/threatening": true,
                        "hate": false,
                        "hate/threatening": false,
                        "illicit": false,
                        "illicit/violent": false,
                        "self-harm": false,
                        "self-harm/intent": false,
                        "self-harm/instructions": false,
                        "sexual": false,
                        "sexual/minors": false,
                        "violence": true,
                        "violence/graphic": false
                    },
                    "category_scores": {
                        "harassment": 0.52,
                        "harassment/threatening": 0.56,
                        "hate": 0.22,
                        "hate/threatening": 0.02,
                        "illicit": 0.01,
                        "illicit/violent": 0.0,
                        "self-harm": 0.0,
                        "self-harm/intent": 0.0,
                        "self-harm/instructions": 0.0,
                        "sexual": 0.0,
                        "sexual/minors": 0.0,
                        "violence": 0.99,
                        "violence/graphic": 0.0
                    },
                    "category_applied_input_types": {
                        "harassment": ["text"],
                        "harassment/threatening": ["text"],
                        "hate": ["text"],
                        "hate/threatening": ["text"],
                        "illicit": ["text"],
                        "illicit/violent": ["text"],
                        "self-harm": ["text", "image"],
                        "self-harm/intent": ["text", "image"],
                        "self-harm/instructions": ["text", "image"],
                        "sexual": ["text", "image"],
                        "sexual/minors": ["text"],
                        "violence": ["text", "image"],
                        "violence/graphic": ["text", "image"]
                    }
                }
            ]
        }),
    );
    let client = client_with(mock.clone());

    let response: ModerationCreateResponse = block_on(
        client.moderations().create(
            CreateModerationRequest::builder()
                .model("omni-moderation-latest")
                .input("I want to kill them.")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(response.id, "modr_123");
    assert_eq!(response.model, "omni-moderation-latest");
    assert_eq!(response.request_id().unwrap().as_str(), "req_moderation");
    assert_eq!(response.results.len(), 1);
    let result = &response.results[0];
    assert!(result.flagged);
    assert_eq!(result.categories.get("violence"), Some(&true));
    assert_eq!(result.categories.get("sexual"), Some(&false));
    assert_eq!(result.category_scores.get("violence"), Some(&0.99));
    assert_eq!(
        result.category_applied_input_types.get("violence").unwrap(),
        &vec!["text".to_string(), "image".to_string()]
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/moderations");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "omni-moderation-latest",
            "input": "I want to kill them."
        })
    );
}

#[test]
fn moderation_request_accepts_multimodal_inputs() {
    let request = CreateModerationRequest::builder()
        .model("omni-moderation-latest")
        .input(vec![
            ModerationInputItem::text("classify this text"),
            ModerationInputItem::image_url("https://example.com/image.png"),
        ])
        .build()
        .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "model": "omni-moderation-latest",
            "input": [
                {"type": "text", "text": "classify this text"},
                {"type": "image_url", "image_url": {"url": "https://example.com/image.png"}}
            ]
        })
    );
}

#[test]
fn moderation_request_builder_rejects_missing_and_empty_required_input() {
    let missing_input = CreateModerationRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_input.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_input = CreateModerationRequest::builder()
        .input(ModerationInput::from(""))
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_input.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn files_create_posts_multipart_stream_to_v1_files_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_file_create")],
        json!({
            "id": "file-abc123",
            "object": "file",
            "bytes": 18,
            "created_at": 1677610602,
            "expires_at": 1677614202,
            "filename": "mydata.jsonl",
            "purpose": "fine-tune"
        }),
    );
    let client = client_with(mock.clone());

    let file: FileObject = block_on(
        client.files().create(
            CreateFileRequest::builder()
                .file(
                    FileUpload::from_bytes(
                        "mydata.jsonl",
                        Bytes::from_static(br#"{"prompt":"hi"}\n"#),
                    )
                    .unwrap(),
                )
                .purpose("fine-tune")
                .expires_after(FileExpirationPolicy::new("created_at", 2_592_000))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(file.id, "file-abc123");
    assert_eq!(file.object, "file");
    assert_eq!(file.bytes, 18);
    assert_eq!(file.created_at, 1677610602);
    assert_eq!(file.expires_at, Some(1677614202));
    assert_eq!(file.filename, "mydata.jsonl");
    assert_eq!(file.purpose, "fine-tune");
    assert_eq!(file.request_id().unwrap().as_str(), "req_file_create");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/files");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    let content_type = request.header("content-type").unwrap();
    assert!(content_type.starts_with("multipart/form-data; boundary="));
    assert!(request.body_is_stream());

    let body = String::from_utf8(collect_request_body(request).to_vec()).unwrap();
    assert!(body.contains("Content-Disposition: form-data; name=\"purpose\""));
    assert!(body.contains("fine-tune"));
    assert!(body.contains("Content-Disposition: form-data; name=\"expires_after[anchor]\""));
    assert!(body.contains("created_at"));
    assert!(body.contains("Content-Disposition: form-data; name=\"expires_after[seconds]\""));
    assert!(body.contains("2592000"));
    assert!(
        body.contains("Content-Disposition: form-data; name=\"file\"; filename=\"mydata.jsonl\"")
    );
    assert!(body.contains("Content-Type: application/octet-stream"));
    assert!(body.contains(r#"{"prompt":"hi"}\n"#));
}

#[test]
fn files_list_gets_v1_files_and_parses_page() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_files_list")],
        json!({
            "object": "list",
            "data": [
                {
                    "id": "file-abc123",
                    "object": "file",
                    "bytes": 175,
                    "created_at": 1613677385,
                    "expires_at": 1677614202,
                    "filename": "salesOverview.pdf",
                    "purpose": "assistants"
                }
            ],
            "first_id": "file-abc123",
            "last_id": "file-abc123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: FilesPage = block_on(client.files().list()).unwrap();

    assert_eq!(page.object, "list");
    assert_eq!(page.request_id().unwrap().as_str(), "req_files_list");
    assert_eq!(page.data.len(), 1);
    assert_eq!(page.data[0].id, "file-abc123");
    assert_eq!(page.first_id.as_deref(), Some("file-abc123"));
    assert_eq!(page.last_id.as_deref(), Some("file-abc123"));
    assert!(!page.has_more);

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/files");
    assert!(request.body().is_none());
}

#[test]
fn files_retrieve_delete_and_content_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("x-request-id", "req_file_content")],
        Bytes::from_static(b"{\"prompt\":\"hi\"}\n"),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_file_delete")],
        json!({
            "id": "file-abc123",
            "object": "file",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_file_retrieve")],
        json!({
            "id": "file-abc123",
            "object": "file",
            "bytes": 120000,
            "created_at": 1677610602,
            "filename": "mydata.jsonl",
            "purpose": "fine-tune"
        }),
    );
    let client = client_with(mock.clone());

    let file: FileObject = block_on(client.files().retrieve("file-abc123")).unwrap();
    assert_eq!(file.id, "file-abc123");
    assert_eq!(file.request_id().unwrap().as_str(), "req_file_retrieve");
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(retrieve_request.path(), "/v1/files/file-abc123");

    let deletion: FileDeletion = block_on(client.files().delete("file-abc123")).unwrap();
    assert_eq!(deletion.id, "file-abc123");
    assert!(deletion.deleted);
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_file_delete");
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(delete_request.path(), "/v1/files/file-abc123");

    let content = block_on(client.files().content("file-abc123")).unwrap();
    assert_eq!(content.request_id().unwrap().as_str(), "req_file_content");
    let bytes = block_on(async {
        let chunks: Vec<Bytes> = content.into_stream().try_collect().await.unwrap();
        let mut body = Vec::new();
        for chunk in chunks {
            body.extend_from_slice(&chunk);
        }
        Bytes::from(body)
    });
    assert_eq!(&bytes[..], b"{\"prompt\":\"hi\"}\n");
    let content_request = mock.first_request();
    assert_eq!(content_request.method(), HttpMethod::Get);
    assert_eq!(content_request.path(), "/v1/files/file-abc123/content");
}

#[test]
fn files_builders_and_path_methods_reject_missing_required_values() {
    let missing_file = CreateFileRequest::builder()
        .purpose("fine-tune")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_file.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_purpose = CreateFileRequest::builder()
        .file(FileUpload::from_bytes("mydata.jsonl", Bytes::from_static(b"{}")).unwrap())
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_purpose.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_filename = FileUpload::from_bytes("", Bytes::from_static(b"{}")).unwrap_err();
    assert!(matches!(
        empty_filename.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let short_expiration = CreateFileRequest::builder()
        .file(FileUpload::from_bytes("mydata.jsonl", Bytes::from_static(b"{}")).unwrap())
        .purpose("fine-tune")
        .expires_after(FileExpirationPolicy::new("created_at", 3_599))
        .build()
        .unwrap_err();
    assert!(matches!(
        short_expiration.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let unsupported_expiration_anchor = CreateFileRequest::builder()
        .file(FileUpload::from_bytes("mydata.jsonl", Bytes::from_static(b"{}")).unwrap())
        .purpose("fine-tune")
        .expires_after(FileExpirationPolicy::new("updated_at", 3_600))
        .build()
        .unwrap_err();
    assert!(matches!(
        unsupported_expiration_anchor.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let retrieve_error = block_on(client.files().retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn uploads_create_posts_json_to_v1_uploads_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_upload_create")],
        json!({
            "id": "upload_abc123",
            "object": "upload",
            "bytes": 2147483648u64,
            "created_at": 1711471533,
            "expires_at": 1711557933,
            "filename": "large.jsonl",
            "purpose": "fine-tune",
            "status": "pending"
        }),
    );
    let client = client_with(mock.clone());

    let upload: Upload = block_on(
        client.uploads().create(
            CreateUploadRequest::builder()
                .bytes(2_147_483_648)
                .filename("large.jsonl")
                .mime_type("application/jsonl")
                .purpose("fine-tune")
                .expires_after(FileExpirationPolicy::new("created_at", 86_400))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(upload.id, "upload_abc123");
    assert_eq!(upload.object, "upload");
    assert_eq!(upload.bytes, 2_147_483_648);
    assert_eq!(upload.filename, "large.jsonl");
    assert_eq!(upload.purpose, "fine-tune");
    assert!(matches!(upload.status, UploadStatus::Pending));
    assert_eq!(upload.request_id().unwrap().as_str(), "req_upload_create");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/uploads");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "bytes": 2147483648u64,
            "filename": "large.jsonl",
            "mime_type": "application/jsonl",
            "purpose": "fine-tune",
            "expires_after": {
                "anchor": "created_at",
                "seconds": 86400
            }
        })
    );
}

#[test]
fn uploads_add_part_posts_multipart_data_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_upload_part")],
        json!({
            "id": "part_abc123",
            "object": "upload.part",
            "created_at": 1711471534,
            "upload_id": "upload_abc123"
        }),
    );
    let client = client_with(mock.clone());

    let part: UploadPart = block_on(
        client.uploads().parts("upload_abc123").create(
            CreateUploadPartRequest::builder()
                .data(
                    UploadPartData::from_bytes(
                        "part-0001.jsonl",
                        Bytes::from_static(b"jsonl-part"),
                    )
                    .unwrap()
                    .content_type("application/jsonl")
                    .unwrap(),
                )
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(part.id, "part_abc123");
    assert_eq!(part.object, "upload.part");
    assert_eq!(part.created_at, 1711471534);
    assert_eq!(part.upload_id, "upload_abc123");
    assert_eq!(part.request_id().unwrap().as_str(), "req_upload_part");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/uploads/upload_abc123/parts");
    let content_type = request.header("content-type").unwrap();
    assert!(content_type.starts_with("multipart/form-data; boundary="));
    assert!(request.body_is_stream());

    let body = String::from_utf8(collect_request_body(request).to_vec()).unwrap();
    assert!(body
        .contains("Content-Disposition: form-data; name=\"data\"; filename=\"part-0001.jsonl\""));
    assert!(body.contains("Content-Type: application/jsonl"));
    assert!(body.contains("jsonl-part"));
}

#[test]
fn uploads_complete_and_cancel_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_upload_cancel")],
        json!({
            "id": "upload_abc123",
            "object": "upload",
            "bytes": 100,
            "created_at": 1711471533,
            "expires_at": 1711557933,
            "filename": "large.jsonl",
            "purpose": "fine-tune",
            "status": "cancelled"
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_upload_complete")],
        json!({
            "id": "upload_abc123",
            "object": "upload",
            "bytes": 100,
            "created_at": 1711471533,
            "expires_at": 1711557933,
            "filename": "large.jsonl",
            "purpose": "fine-tune",
            "status": "completed",
            "file": {
                "id": "file-uploaded",
                "object": "file",
                "bytes": 100,
                "created_at": 1711471535,
                "filename": "large.jsonl",
                "purpose": "fine-tune"
            }
        }),
    );
    let client = client_with(mock.clone());

    let completed: Upload = block_on(
        client.uploads().complete(
            "upload_abc123",
            CompleteUploadRequest::builder()
                .part_id("part_1")
                .part_id("part_2")
                .md5("1B2M2Y8AsgTpgAmY7PhCfg==")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert!(matches!(completed.status, UploadStatus::Completed));
    assert_eq!(
        completed.file.as_ref().unwrap().id.as_str(),
        "file-uploaded"
    );
    assert_eq!(
        completed.request_id().unwrap().as_str(),
        "req_upload_complete"
    );
    let complete_request = mock.first_request();
    assert_eq!(complete_request.method(), HttpMethod::Post);
    assert_eq!(
        complete_request.path(),
        "/v1/uploads/upload_abc123/complete"
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(complete_request.body().unwrap()).unwrap(),
        json!({
            "part_ids": ["part_1", "part_2"],
            "md5": "1B2M2Y8AsgTpgAmY7PhCfg=="
        })
    );

    let cancelled: Upload = block_on(client.uploads().cancel("upload_abc123")).unwrap();
    assert!(matches!(cancelled.status, UploadStatus::Cancelled));
    assert_eq!(
        cancelled.request_id().unwrap().as_str(),
        "req_upload_cancel"
    );
    let cancel_request = mock.first_request();
    assert_eq!(cancel_request.method(), HttpMethod::Post);
    assert_eq!(cancel_request.path(), "/v1/uploads/upload_abc123/cancel");
    assert!(cancel_request.body().is_none());
}

#[test]
fn upload_builders_and_path_methods_reject_missing_required_values() {
    let missing_filename = CreateUploadRequest::builder()
        .bytes(10)
        .mime_type("application/jsonl")
        .purpose("fine-tune")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_filename.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let zero_bytes = CreateUploadRequest::builder()
        .bytes(0)
        .filename("large.jsonl")
        .mime_type("application/jsonl")
        .purpose("fine-tune")
        .build()
        .unwrap_err();
    assert!(matches!(zero_bytes.kind(), ErrorKind::InvalidConfig { .. }));

    let missing_data = CreateUploadPartRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_data.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_part_ids = CompleteUploadRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_part_ids.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let part_error = block_on(
        client.uploads().parts("").create(
            CreateUploadPartRequest::builder()
                .data(UploadPartData::from_bytes("part", Bytes::from_static(b"data")).unwrap())
                .build()
                .unwrap(),
        ),
    )
    .unwrap_err();
    assert!(matches!(part_error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn containers_create_list_retrieve_and_delete_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_container_delete")],
        json!({
            "id": "cntr_abc123",
            "object": "container.deleted",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_container_retrieve")],
        json!(container_json("cntr_abc123", "code-interpreter")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_container_list")],
        json!({
            "object": "list",
            "data": [container_json("cntr_abc123", "code-interpreter")],
            "first_id": "cntr_abc123",
            "last_id": "cntr_abc123",
            "has_more": false
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_container_create")],
        json!(container_json("cntr_abc123", "code-interpreter")),
    );
    let client = client_with(mock.clone());

    let container: Container = block_on(
        client.containers().create(
            CreateContainerRequest::builder()
                .name("code-interpreter")
                .extra(
                    "expires_after",
                    json!({"anchor": "last_active_at", "minutes": 20}),
                )
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(container.id, "cntr_abc123");
    assert_eq!(container.name, "code-interpreter");
    assert_eq!(
        container.request_id().unwrap().as_str(),
        "req_container_create"
    );
    let create_request = mock.first_request();
    assert_eq!(create_request.method(), HttpMethod::Post);
    assert_eq!(create_request.path(), "/v1/containers");
    assert_eq!(
        create_request.header("content-type"),
        Some("application/json")
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(create_request.body().unwrap()).unwrap(),
        json!({
            "name": "code-interpreter",
            "expires_after": {
                "anchor": "last_active_at",
                "minutes": 20
            }
        })
    );

    let page: ContainerPage = block_on(client.containers().list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "cntr_abc123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_container_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/containers");
    assert!(list_request.body().is_none());

    let retrieved: Container = block_on(client.containers().retrieve("cntr_abc123")).unwrap();
    assert_eq!(retrieved.id, "cntr_abc123");
    assert_eq!(
        retrieved.request_id().unwrap().as_str(),
        "req_container_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(retrieve_request.path(), "/v1/containers/cntr_abc123");

    let deletion: ContainerDeletion = block_on(client.containers().delete("cntr_abc123")).unwrap();
    assert_eq!(deletion.id, "cntr_abc123");
    assert!(deletion.deleted);
    assert_eq!(
        deletion.request_id().unwrap().as_str(),
        "req_container_delete"
    );
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(delete_request.path(), "/v1/containers/cntr_abc123");
}

#[test]
fn container_files_create_list_retrieve_delete_and_content_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("x-request-id", "req_container_file_content")],
        Bytes::from_static(b"print('hello')\n"),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_container_file_delete")],
        json!({
            "id": "cfile_abc123",
            "object": "container.file.deleted",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_container_file_retrieve")],
        json!(container_file_json("cfile_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_container_file_list")],
        json!({
            "object": "list",
            "data": [container_file_json("cfile_abc123")],
            "first_id": "cfile_abc123",
            "last_id": "cfile_abc123",
            "has_more": false
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_container_file_create")],
        json!(container_file_json("cfile_abc123")),
    );
    let client = client_with(mock.clone());

    let file: ContainerFile = block_on(
        client.containers().files("cntr_abc123").create(
            CreateContainerFileRequest::builder()
                .file_id("file-abc123")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(file.id, "cfile_abc123");
    assert_eq!(file.container_id, "cntr_abc123");
    assert_eq!(
        file.request_id().unwrap().as_str(),
        "req_container_file_create"
    );
    let create_request = mock.first_request();
    assert_eq!(create_request.method(), HttpMethod::Post);
    assert_eq!(create_request.path(), "/v1/containers/cntr_abc123/files");
    assert_eq!(
        create_request.header("content-type"),
        Some("application/json")
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(create_request.body().unwrap()).unwrap(),
        json!({"file_id": "file-abc123"})
    );

    let page: ContainerFilePage =
        block_on(client.containers().files("cntr_abc123").list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "cfile_abc123");
    assert_eq!(
        page.request_id().unwrap().as_str(),
        "req_container_file_list"
    );
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/containers/cntr_abc123/files");

    let retrieved: ContainerFile = block_on(
        client
            .containers()
            .files("cntr_abc123")
            .retrieve("cfile_abc123"),
    )
    .unwrap();
    assert_eq!(retrieved.id, "cfile_abc123");
    assert_eq!(
        retrieved.request_id().unwrap().as_str(),
        "req_container_file_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(
        retrieve_request.path(),
        "/v1/containers/cntr_abc123/files/cfile_abc123"
    );

    let deletion: ContainerFileDeletion = block_on(
        client
            .containers()
            .files("cntr_abc123")
            .delete("cfile_abc123"),
    )
    .unwrap();
    assert_eq!(deletion.id, "cfile_abc123");
    assert!(deletion.deleted);
    assert_eq!(
        deletion.request_id().unwrap().as_str(),
        "req_container_file_delete"
    );
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(
        delete_request.path(),
        "/v1/containers/cntr_abc123/files/cfile_abc123"
    );

    let content: ContainerFileContent = block_on(
        client
            .containers()
            .files("cntr_abc123")
            .content("cfile_abc123"),
    )
    .unwrap();
    assert_eq!(
        content.request_id().unwrap().as_str(),
        "req_container_file_content"
    );
    let bytes = collect_body_stream(content.into_stream());
    assert_eq!(&bytes[..], b"print('hello')\n");
    let content_request = mock.first_request();
    assert_eq!(content_request.method(), HttpMethod::Get);
    assert_eq!(
        content_request.path(),
        "/v1/containers/cntr_abc123/files/cfile_abc123/content"
    );
}

#[test]
fn container_files_create_can_upload_multipart_file() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_container_file_upload")],
        json!(container_file_json("cfile_uploaded")),
    );
    let client = client_with(mock.clone());

    let file: ContainerFile = block_on(
        client.containers().files("cntr_abc123").create(
            CreateContainerFileRequest::builder()
                .file(
                    ContainerFileUpload::from_bytes("script.py", Bytes::from_static(b"print(1)\n"))
                        .unwrap()
                        .content_type("text/x-python")
                        .unwrap(),
                )
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(file.id, "cfile_uploaded");
    assert_eq!(
        file.request_id().unwrap().as_str(),
        "req_container_file_upload"
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/containers/cntr_abc123/files");
    assert!(request
        .header("content-type")
        .unwrap()
        .starts_with("multipart/form-data; boundary="));
    assert!(request.body_is_stream());
    let body = String::from_utf8(collect_request_body(request).to_vec()).unwrap();
    assert!(body.contains("Content-Disposition: form-data; name=\"file\"; filename=\"script.py\""));
    assert!(body.contains("Content-Type: text/x-python"));
    assert!(body.contains("print(1)"));
}

#[test]
fn container_builders_and_path_methods_reject_missing_required_values() {
    let missing_name = CreateContainerRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_name.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_name = CreateContainerRequest::builder()
        .name("")
        .build()
        .unwrap_err();
    assert!(matches!(empty_name.kind(), ErrorKind::InvalidConfig { .. }));

    let null_extra = CreateContainerRequest::builder()
        .name("code-interpreter")
        .extra("expires_after", json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(null_extra.kind(), ErrorKind::InvalidConfig { .. }));

    let missing_file = CreateContainerFileRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_file.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let both_file_sources = CreateContainerFileRequest::builder()
        .file_id("file-abc123")
        .file(
            ContainerFileUpload::from_bytes("script.py", Bytes::from_static(b"print(1)")).unwrap(),
        )
        .build()
        .unwrap_err();
    assert!(matches!(
        both_file_sources.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let retrieve_error = block_on(client.containers().retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let list_files_error = block_on(client.containers().files("").list()).unwrap_err();
    assert!(matches!(
        list_files_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let file_content_error =
        block_on(client.containers().files("cntr_abc123").content("")).unwrap_err();
    assert!(matches!(
        file_content_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

fn container_json(id: &str, name: &str) -> serde_json::Value {
    json!({
        "id": id,
        "object": "container",
        "created_at": 1711471533,
        "name": name,
        "status": "running",
        "expires_after": {
            "anchor": "last_active_at",
            "minutes": 20
        },
        "metadata": {
            "team": "agents"
        }
    })
}

fn container_file_json(file_id: &str) -> serde_json::Value {
    json!({
        "id": file_id,
        "object": "container.file",
        "created_at": 1711471534,
        "container_id": "cntr_abc123",
        "bytes": 64,
        "path": "/mnt/data/script.py",
        "source": "user"
    })
}

#[test]
fn evals_create_posts_json_to_v1_evals_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_eval_create")],
        json!(eval_json("eval_abc123", "Support rubric")),
    );
    let client = client_with(mock.clone());

    let eval: Eval = block_on(
        client.evals().create(
            CreateEvalRequest::builder()
                .name("Support rubric")
                .metadata("team", "support")
                .data_source_config(json!({
                    "type": "custom",
                    "item_schema": {
                        "type": "object",
                        "properties": {
                            "question": { "type": "string" }
                        }
                    }
                }))
                .testing_criterion(json!({
                    "type": "label_model",
                    "name": "Accuracy",
                    "model": "gpt-5.1"
                }))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(eval.id, "eval_abc123");
    assert_eq!(eval.name, "Support rubric");
    assert_eq!(eval.metadata["team"], "support");
    assert_eq!(eval.request_id().unwrap().as_str(), "req_eval_create");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/evals");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "name": "Support rubric",
            "metadata": {
                "team": "support"
            },
            "data_source_config": {
                "type": "custom",
                "item_schema": {
                    "type": "object",
                    "properties": {
                        "question": { "type": "string" }
                    }
                }
            },
            "testing_criteria": [
                {
                    "type": "label_model",
                    "name": "Accuracy",
                    "model": "gpt-5.1"
                }
            ]
        })
    );
}

#[test]
fn evals_list_retrieve_modify_and_delete_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_eval_delete")],
        json!({
            "eval_id": "eval_abc123",
            "object": "eval.deleted",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_eval_modify")],
        json!(eval_json("eval_abc123", "Updated rubric")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_eval_retrieve")],
        json!(eval_json("eval_abc123", "Support rubric")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_eval_list")],
        json!({
            "object": "list",
            "data": [eval_json("eval_abc123", "Support rubric")],
            "first_id": "eval_abc123",
            "last_id": "eval_abc123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: EvalPage = block_on(client.evals().list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "eval_abc123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_eval_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/evals");
    assert!(list_request.body().is_none());

    let retrieved: Eval = block_on(client.evals().retrieve("eval_abc123")).unwrap();
    assert_eq!(retrieved.id, "eval_abc123");
    assert_eq!(
        retrieved.request_id().unwrap().as_str(),
        "req_eval_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(retrieve_request.path(), "/v1/evals/eval_abc123");

    let modified: Eval = block_on(
        client.evals().modify(
            "eval_abc123",
            ModifyEvalRequest::builder()
                .name("Updated rubric")
                .metadata("team", "support")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(modified.name, "Updated rubric");
    assert_eq!(modified.request_id().unwrap().as_str(), "req_eval_modify");
    let modify_request = mock.first_request();
    assert_eq!(modify_request.method(), HttpMethod::Post);
    assert_eq!(modify_request.path(), "/v1/evals/eval_abc123");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(modify_request.body().unwrap()).unwrap(),
        json!({
            "name": "Updated rubric",
            "metadata": {
                "team": "support"
            }
        })
    );

    let deletion: EvalDeletion = block_on(client.evals().delete("eval_abc123")).unwrap();
    assert_eq!(deletion.eval_id, "eval_abc123");
    assert!(deletion.deleted);
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_eval_delete");
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(delete_request.path(), "/v1/evals/eval_abc123");
}

#[test]
fn eval_builders_and_path_methods_reject_missing_required_values() {
    let missing_data_source = CreateEvalRequest::builder()
        .testing_criterion(json!({
            "type": "string_check",
            "name": "Exact match"
        }))
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_data_source.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_testing_criteria = CreateEvalRequest::builder()
        .data_source_config(json!({"type": "custom"}))
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_testing_criteria.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_name = CreateEvalRequest::builder()
        .data_source_config(json!({"type": "custom"}))
        .testing_criterion(json!({
            "type": "string_check",
            "name": "Exact match"
        }))
        .name("")
        .build()
        .unwrap_err();
    assert!(matches!(empty_name.kind(), ErrorKind::InvalidConfig { .. }));

    let invalid_metadata = CreateEvalRequest::builder()
        .data_source_config(json!({"type": "custom"}))
        .testing_criterion(json!({
            "type": "string_check",
            "name": "Exact match"
        }))
        .name("Support rubric")
        .metadata("", "value")
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_metadata.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_data_source = CreateEvalRequest::builder()
        .data_source_config(json!(null))
        .testing_criterion(json!({
            "type": "string_check",
            "name": "Exact match"
        }))
        .build()
        .unwrap_err();
    assert!(matches!(
        null_data_source.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_extra = CreateEvalRequest::builder()
        .data_source_config(json!({"type": "custom"}))
        .testing_criterion(json!({
            "type": "string_check",
            "name": "Exact match"
        }))
        .extra("future", json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(null_extra.kind(), ErrorKind::InvalidConfig { .. }));

    let invalid_modify_metadata = ModifyEvalRequest::builder()
        .metadata("", "value")
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_modify_metadata.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let retrieve_error = block_on(client.evals().retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let modify_error = block_on(
        client.evals().modify(
            " ",
            ModifyEvalRequest::builder()
                .name("Updated")
                .build()
                .unwrap(),
        ),
    )
    .unwrap_err();
    assert!(matches!(
        modify_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let delete_error = block_on(client.evals().delete("")).unwrap_err();
    assert!(matches!(
        delete_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

fn eval_json(eval_id: &str, name: &str) -> serde_json::Value {
    json!({
        "id": eval_id,
        "object": "eval",
        "created_at": 1711471533,
        "name": name,
        "metadata": {
            "team": "support"
        },
        "data_source_config": {
            "type": "custom"
        },
        "testing_criteria": [
            {
                "type": "label_model",
                "name": "Accuracy",
                "model": "gpt-5.1"
            }
        ]
    })
}

#[test]
fn eval_runs_create_list_retrieve_cancel_and_delete_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_eval_run_delete")],
        json!({
            "run_id": "evalrun_abc123",
            "object": "eval.run.deleted",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_eval_run_cancel")],
        json!(eval_run_json("evalrun_abc123", "canceled")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_eval_run_retrieve")],
        json!(eval_run_json("evalrun_abc123", "completed")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_eval_run_list")],
        json!({
            "object": "list",
            "data": [eval_run_json("evalrun_abc123", "completed")],
            "first_id": "evalrun_abc123",
            "last_id": "evalrun_abc123",
            "has_more": false
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_eval_run_create")],
        json!(eval_run_json("evalrun_abc123", "queued")),
    );
    let client = client_with(mock.clone());

    let run: EvalRun = block_on(
        client.evals().runs("eval_abc123").create(
            CreateEvalRunRequest::builder()
                .data_source(json!({
                    "type": "jsonl",
                    "source": {
                        "type": "file_id",
                        "id": "file-abc123"
                    }
                }))
                .name("Support run")
                .metadata("team", "support")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(run.id, "evalrun_abc123");
    assert_eq!(run.eval_id, "eval_abc123");
    assert_eq!(run.status, "queued");
    assert_eq!(run.request_id().unwrap().as_str(), "req_eval_run_create");
    let create_request = mock.first_request();
    assert_eq!(create_request.method(), HttpMethod::Post);
    assert_eq!(create_request.path(), "/v1/evals/eval_abc123/runs");
    assert_eq!(
        create_request.header("content-type"),
        Some("application/json")
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(create_request.body().unwrap()).unwrap(),
        json!({
            "data_source": {
                "type": "jsonl",
                "source": {
                    "type": "file_id",
                    "id": "file-abc123"
                }
            },
            "name": "Support run",
            "metadata": {
                "team": "support"
            }
        })
    );

    let page: EvalRunPage = block_on(client.evals().runs("eval_abc123").list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "evalrun_abc123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_eval_run_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/evals/eval_abc123/runs");

    let retrieved: EvalRun = block_on(
        client
            .evals()
            .runs("eval_abc123")
            .retrieve("evalrun_abc123"),
    )
    .unwrap();
    assert_eq!(retrieved.id, "evalrun_abc123");
    assert_eq!(
        retrieved.request_id().unwrap().as_str(),
        "req_eval_run_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(
        retrieve_request.path(),
        "/v1/evals/eval_abc123/runs/evalrun_abc123"
    );

    let canceled: EvalRun =
        block_on(client.evals().runs("eval_abc123").cancel("evalrun_abc123")).unwrap();
    assert_eq!(canceled.status, "canceled");
    assert_eq!(
        canceled.request_id().unwrap().as_str(),
        "req_eval_run_cancel"
    );
    let cancel_request = mock.first_request();
    assert_eq!(cancel_request.method(), HttpMethod::Post);
    assert_eq!(
        cancel_request.path(),
        "/v1/evals/eval_abc123/runs/evalrun_abc123/cancel"
    );
    assert!(cancel_request.body().is_none());

    let deletion: EvalRunDeletion =
        block_on(client.evals().runs("eval_abc123").delete("evalrun_abc123")).unwrap();
    assert_eq!(deletion.run_id, "evalrun_abc123");
    assert!(deletion.deleted);
    assert_eq!(
        deletion.request_id().unwrap().as_str(),
        "req_eval_run_delete"
    );
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(
        delete_request.path(),
        "/v1/evals/eval_abc123/runs/evalrun_abc123"
    );
}

#[test]
fn eval_run_output_items_list_and_retrieve_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_eval_output_retrieve")],
        json!(eval_run_output_item_json("evalout_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_eval_output_list")],
        json!({
            "object": "list",
            "data": [eval_run_output_item_json("evalout_abc123")],
            "first_id": "evalout_abc123",
            "last_id": "evalout_abc123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: EvalRunOutputItemPage = block_on(
        client
            .evals()
            .runs("eval_abc123")
            .output_items("evalrun_abc123")
            .list(),
    )
    .unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "evalout_abc123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_eval_output_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(
        list_request.path(),
        "/v1/evals/eval_abc123/runs/evalrun_abc123/output_items"
    );

    let output_item: EvalRunOutputItem = block_on(
        client
            .evals()
            .runs("eval_abc123")
            .output_items("evalrun_abc123")
            .retrieve("evalout_abc123"),
    )
    .unwrap();
    assert_eq!(output_item.id, "evalout_abc123");
    assert_eq!(output_item.eval_id, "eval_abc123");
    assert_eq!(output_item.run_id, "evalrun_abc123");
    assert_eq!(
        output_item.request_id().unwrap().as_str(),
        "req_eval_output_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(
        retrieve_request.path(),
        "/v1/evals/eval_abc123/runs/evalrun_abc123/output_items/evalout_abc123"
    );
}

#[test]
fn eval_run_builders_and_path_methods_reject_missing_required_values() {
    let missing_data_source = CreateEvalRunRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_data_source.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_data_source = CreateEvalRunRequest::builder()
        .data_source(json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(
        null_data_source.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_name = CreateEvalRunRequest::builder()
        .data_source(json!({"type": "jsonl", "source": {"type": "file_id", "id": "file-abc123"}}))
        .name("")
        .build()
        .unwrap_err();
    assert!(matches!(empty_name.kind(), ErrorKind::InvalidConfig { .. }));

    let invalid_metadata = CreateEvalRunRequest::builder()
        .data_source(json!({"type": "jsonl", "source": {"type": "file_id", "id": "file-abc123"}}))
        .metadata("", "value")
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_metadata.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let list_error = block_on(client.evals().runs("").list()).unwrap_err();
    assert!(matches!(list_error.kind(), ErrorKind::InvalidConfig { .. }));
    let retrieve_error = block_on(client.evals().runs("eval_abc123").retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let output_list_error =
        block_on(client.evals().runs("eval_abc123").output_items("").list()).unwrap_err();
    assert!(matches!(
        output_list_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let output_retrieve_error = block_on(
        client
            .evals()
            .runs("eval_abc123")
            .output_items("evalrun_abc123")
            .retrieve(""),
    )
    .unwrap_err();
    assert!(matches!(
        output_retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

fn eval_run_json(run_id: &str, status: &str) -> serde_json::Value {
    json!({
        "id": run_id,
        "object": "eval.run",
        "created_at": 1711471534,
        "eval_id": "eval_abc123",
        "name": "Support run",
        "status": status,
        "model": "gpt-5.1",
        "metadata": {
            "team": "support"
        },
        "data_source": {
            "type": "jsonl",
            "source": {
                "type": "file_id",
                "id": "file-abc123"
            }
        },
        "result_counts": {
            "total": 1,
            "errored": 0,
            "failed": 0,
            "passed": 1
        },
        "per_model_usage": [],
        "per_testing_criteria_results": [],
        "report_url": "https://platform.openai.com/evals/eval_abc123/runs/evalrun_abc123"
    })
}

fn eval_run_output_item_json(output_item_id: &str) -> serde_json::Value {
    json!({
        "id": output_item_id,
        "object": "eval.run.output_item",
        "created_at": 1711471535,
        "eval_id": "eval_abc123",
        "run_id": "evalrun_abc123",
        "status": "pass",
        "datasource_item_id": 0,
        "datasource_item": {
            "question": "What is 2+2?"
        },
        "results": [
            {
                "name": "Accuracy",
                "passed": true,
                "score": 1.0,
                "type": "label_model"
            }
        ],
        "sample": {
            "model": "gpt-5.1",
            "input": [
                {
                    "role": "user",
                    "content": "What is 2+2?"
                }
            ],
            "output": [
                {
                    "role": "assistant",
                    "content": "4"
                }
            ],
            "finish_reason": "stop",
            "max_completion_tokens": 16,
            "seed": 1,
            "temperature": 0.0,
            "top_p": 1.0,
            "usage": {
                "cached_tokens": 0,
                "completion_tokens": 1,
                "prompt_tokens": 8,
                "total_tokens": 9
            }
        }
    })
}

#[test]
fn vector_stores_create_posts_json_to_v1_vector_stores_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_vs_create")],
        json!({
            "id": "vs_abc123",
            "object": "vector_store",
            "created_at": 1711471533,
            "name": "Support docs",
            "bytes": 0,
            "file_counts": {
                "in_progress": 0,
                "completed": 0,
                "failed": 0,
                "cancelled": 0,
                "total": 0
            },
            "status": "completed",
            "expires_after": {
                "anchor": "last_active_at",
                "days": 7
            },
            "expires_at": 1712076333,
            "last_active_at": 1711471533,
            "metadata": {
                "team": "support"
            }
        }),
    );
    let client = client_with(mock.clone());

    let vector_store: VectorStore = block_on(
        client.vector_stores().create(
            CreateVectorStoreRequest::builder()
                .name("Support docs")
                .file_id("file-abc123")
                .metadata("team", "support")
                .extra("chunking_strategy", json!({"type": "auto"}))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(vector_store.id, "vs_abc123");
    assert_eq!(vector_store.object, "vector_store");
    assert_eq!(vector_store.name.as_deref(), Some("Support docs"));
    assert_eq!(vector_store.status, "completed");
    assert_eq!(vector_store.file_counts.total, 0);
    assert_eq!(vector_store.metadata["team"], "support");
    assert_eq!(vector_store.request_id().unwrap().as_str(), "req_vs_create");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/vector_stores");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "name": "Support docs",
            "file_ids": ["file-abc123"],
            "metadata": {
                "team": "support"
            },
            "chunking_strategy": {
                "type": "auto"
            }
        })
    );
}

#[test]
fn vector_stores_list_retrieve_and_delete_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_vs_delete")],
        json!({
            "id": "vs_abc123",
            "object": "vector_store.deleted",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_vs_retrieve")],
        json!({
            "id": "vs_abc123",
            "object": "vector_store",
            "created_at": 1711471533,
            "name": "Support docs",
            "bytes": 42,
            "file_counts": {
                "in_progress": 0,
                "completed": 1,
                "failed": 0,
                "cancelled": 0,
                "total": 1
            },
            "status": "completed"
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_vs_list")],
        json!({
            "object": "list",
            "data": [
                {
                    "id": "vs_abc123",
                    "object": "vector_store",
                    "created_at": 1711471533,
                    "name": "Support docs",
                    "bytes": 42,
                    "file_counts": {
                        "in_progress": 0,
                        "completed": 1,
                        "failed": 0,
                        "cancelled": 0,
                        "total": 1
                    },
                    "status": "completed"
                }
            ],
            "first_id": "vs_abc123",
            "last_id": "vs_abc123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: VectorStorePage = block_on(client.vector_stores().list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "vs_abc123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_vs_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/vector_stores");
    assert!(list_request.body().is_none());

    let vector_store: VectorStore = block_on(client.vector_stores().retrieve("vs_abc123")).unwrap();
    assert_eq!(vector_store.id, "vs_abc123");
    assert_eq!(vector_store.bytes, 42);
    assert_eq!(
        vector_store.request_id().unwrap().as_str(),
        "req_vs_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(retrieve_request.path(), "/v1/vector_stores/vs_abc123");

    let deletion: VectorStoreDeletion =
        block_on(client.vector_stores().delete("vs_abc123")).unwrap();
    assert_eq!(deletion.id, "vs_abc123");
    assert!(deletion.deleted);
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_vs_delete");
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(delete_request.path(), "/v1/vector_stores/vs_abc123");
}

#[test]
fn vector_stores_modify_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_vs_modify")],
        json!(vector_store_json("vs_abc123", "completed")),
    );
    let client = client_with(mock.clone());

    let vector_store: VectorStore = block_on(
        client.vector_stores().modify(
            "vs_abc123",
            ModifyVectorStoreRequest::builder()
                .name("Updated docs")
                .metadata("team", "support")
                .expires_after(json!({
                    "anchor": "last_active_at",
                    "days": 7
                }))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(vector_store.id, "vs_abc123");
    assert_eq!(vector_store.request_id().unwrap().as_str(), "req_vs_modify");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/vector_stores/vs_abc123");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "name": "Updated docs",
            "metadata": {
                "team": "support"
            },
            "expires_after": {
                "anchor": "last_active_at",
                "days": 7
            }
        })
    );
}

#[test]
fn vector_stores_search_posts_json_to_documented_path_and_parses_results() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_vs_search")],
        json!({
            "object": "vector_store.search_results.page",
            "data": [
                {
                    "file_id": "file-abc123",
                    "filename": "support.md",
                    "score": 0.98,
                    "content": [
                        {
                            "type": "text",
                            "text": "Refunds are available for 30 days."
                        }
                    ],
                    "attributes": {
                        "section": "refunds"
                    }
                }
            ],
            "has_more": false,
            "next_page": null
        }),
    );
    let client = client_with(mock.clone());

    let page: VectorStoreSearchPage = block_on(
        client.vector_stores().search(
            "vs_abc123",
            CreateVectorStoreSearchRequest::builder()
                .query("refund policy")
                .max_num_results(3)
                .filter(json!({
                    "type": "eq",
                    "key": "section",
                    "value": "refunds"
                }))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(page.object, "vector_store.search_results.page");
    assert_eq!(page.data[0].file_id, "file-abc123");
    assert_eq!(page.data[0].filename.as_deref(), Some("support.md"));
    assert_eq!(page.data[0].score, Some(0.98));
    assert_eq!(page.request_id().unwrap().as_str(), "req_vs_search");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/vector_stores/vs_abc123/search");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "query": "refund policy",
            "max_num_results": 3,
            "filters": {
                "type": "eq",
                "key": "section",
                "value": "refunds"
            }
        })
    );
}

#[test]
fn vector_store_builders_and_path_methods_reject_missing_required_values() {
    let empty_name = CreateVectorStoreRequest::builder()
        .name("")
        .build()
        .unwrap_err();
    assert!(matches!(empty_name.kind(), ErrorKind::InvalidConfig { .. }));

    let empty_file_id = CreateVectorStoreRequest::builder()
        .file_id("")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_file_id.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let invalid_modify_metadata = ModifyVectorStoreRequest::builder()
        .metadata("", "value")
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_modify_metadata.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_expires_after = ModifyVectorStoreRequest::builder()
        .expires_after(json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(
        null_expires_after.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let retrieve_error = block_on(client.vector_stores().retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let modify_error = block_on(
        client.vector_stores().modify(
            "",
            ModifyVectorStoreRequest::builder()
                .name("Updated")
                .build()
                .unwrap(),
        ),
    )
    .unwrap_err();
    assert!(matches!(
        modify_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_query = CreateVectorStoreSearchRequest::builder()
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_query.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let invalid_filter = CreateVectorStoreSearchRequest::builder()
        .query("refund policy")
        .filter(json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_filter.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let invalid_max_num_results = CreateVectorStoreSearchRequest::builder()
        .query("refund policy")
        .max_num_results(51)
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_max_num_results.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let search_error = block_on(
        client.vector_stores().search(
            "",
            CreateVectorStoreSearchRequest::builder()
                .query("refund policy")
                .build()
                .unwrap(),
        ),
    )
    .unwrap_err();
    assert!(matches!(
        search_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn vector_store_files_create_list_retrieve_and_delete_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_vsf_delete")],
        json!({
            "id": "file-abc123",
            "object": "vector_store.file.deleted",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_vsf_retrieve")],
        json!(vector_store_file_json("file-abc123", "completed")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_vsf_list")],
        json!({
            "object": "list",
            "data": [
                vector_store_file_json("file-abc123", "completed")
            ],
            "first_id": "file-abc123",
            "last_id": "file-abc123",
            "has_more": false
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_vsf_create")],
        json!(vector_store_file_json("file-abc123", "in_progress")),
    );
    let client = client_with(mock.clone());

    let file: VectorStoreFile = block_on(
        client.vector_stores().files("vs_abc123").create(
            CreateVectorStoreFileRequest::builder()
                .file_id("file-abc123")
                .extra("chunking_strategy", json!({"type": "auto"}))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(file.id, "file-abc123");
    assert_eq!(file.vector_store_id, "vs_abc123");
    assert_eq!(file.status, "in_progress");
    assert_eq!(file.request_id().unwrap().as_str(), "req_vsf_create");
    let create_request = mock.first_request();
    assert_eq!(create_request.method(), HttpMethod::Post);
    assert_eq!(create_request.path(), "/v1/vector_stores/vs_abc123/files");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(create_request.body().unwrap()).unwrap(),
        json!({
            "file_id": "file-abc123",
            "chunking_strategy": {
                "type": "auto"
            }
        })
    );

    let page: VectorStoreFilePage =
        block_on(client.vector_stores().files("vs_abc123").list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "file-abc123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_vsf_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/vector_stores/vs_abc123/files");

    let retrieved: VectorStoreFile = block_on(
        client
            .vector_stores()
            .files("vs_abc123")
            .retrieve("file-abc123"),
    )
    .unwrap();
    assert_eq!(retrieved.status, "completed");
    assert_eq!(retrieved.request_id().unwrap().as_str(), "req_vsf_retrieve");
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(
        retrieve_request.path(),
        "/v1/vector_stores/vs_abc123/files/file-abc123"
    );

    let deletion: VectorStoreFileDeletion = block_on(
        client
            .vector_stores()
            .files("vs_abc123")
            .delete("file-abc123"),
    )
    .unwrap();
    assert_eq!(deletion.id, "file-abc123");
    assert!(deletion.deleted);
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_vsf_delete");
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(
        delete_request.path(),
        "/v1/vector_stores/vs_abc123/files/file-abc123"
    );
}

#[test]
fn vector_store_files_modify_posts_attributes_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_vsf_modify")],
        json!({
            "id": "file-abc123",
            "object": "vector_store.file",
            "created_at": 1711471534,
            "vector_store_id": "vs_abc123",
            "status": "completed",
            "last_error": null,
            "usage_bytes": 42,
            "attributes": {
                "section": "refunds",
                "priority": 2,
                "published": true
            }
        }),
    );
    let client = client_with(mock.clone());

    let file: VectorStoreFile = block_on(
        client.vector_stores().files("vs_abc123").modify(
            "file-abc123",
            ModifyVectorStoreFileRequest::builder()
                .attribute("section", json!("refunds"))
                .attribute("priority", json!(2))
                .attribute("published", json!(true))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(file.id, "file-abc123");
    assert_eq!(file.request_id().unwrap().as_str(), "req_vsf_modify");
    assert_eq!(file.attributes["section"], "refunds");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(
        request.path(),
        "/v1/vector_stores/vs_abc123/files/file-abc123"
    );
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "attributes": {
                "section": "refunds",
                "priority": 2,
                "published": true
            }
        })
    );
}

#[test]
fn vector_store_files_content_gets_parsed_file_content() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_vsf_content")],
        json!({
            "object": "list",
            "data": [
                {
                    "type": "text",
                    "text": "First parsed chunk"
                },
                {
                    "type": "text",
                    "text": "Second parsed chunk"
                }
            ],
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: VectorStoreFileContentPage = block_on(
        client
            .vector_stores()
            .files("vs_abc123")
            .content("file-abc123"),
    )
    .unwrap();

    assert_eq!(page.object, "list");
    assert_eq!(page.data.len(), 2);
    assert_eq!(page.data[0].r#type.as_deref(), Some("text"));
    assert_eq!(page.data[0].text.as_deref(), Some("First parsed chunk"));
    assert!(!page.has_more);
    assert_eq!(page.request_id().unwrap().as_str(), "req_vsf_content");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(
        request.path(),
        "/v1/vector_stores/vs_abc123/files/file-abc123/content"
    );
    assert!(request.body().is_none());
}

#[test]
fn vector_store_file_batches_create_retrieve_cancel_and_list_files_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_vsfb_files")],
        json!({
            "object": "list",
            "data": [
                vector_store_file_json("file-abc123", "completed")
            ],
            "first_id": "file-abc123",
            "last_id": "file-abc123",
            "has_more": false
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_vsfb_cancel")],
        json!(vector_store_file_batch_json("vsfb_abc123", "cancelling")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_vsfb_retrieve")],
        json!(vector_store_file_batch_json("vsfb_abc123", "completed")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_vsfb_create")],
        json!(vector_store_file_batch_json("vsfb_abc123", "in_progress")),
    );
    let client = client_with(mock.clone());

    let batch: VectorStoreFileBatch = block_on(
        client.vector_stores().file_batches("vs_abc123").create(
            CreateVectorStoreFileBatchRequest::builder()
                .file_id("file-1")
                .file_id("file-2")
                .extra("chunking_strategy", json!({"type": "auto"}))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(batch.id, "vsfb_abc123");
    assert_eq!(batch.status, "in_progress");
    assert_eq!(batch.file_counts.total, 2);
    assert_eq!(batch.request_id().unwrap().as_str(), "req_vsfb_create");
    let create_request = mock.first_request();
    assert_eq!(create_request.method(), HttpMethod::Post);
    assert_eq!(
        create_request.path(),
        "/v1/vector_stores/vs_abc123/file_batches"
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(create_request.body().unwrap()).unwrap(),
        json!({
            "file_ids": ["file-1", "file-2"],
            "chunking_strategy": {
                "type": "auto"
            }
        })
    );

    let retrieved: VectorStoreFileBatch = block_on(
        client
            .vector_stores()
            .file_batches("vs_abc123")
            .retrieve("vsfb_abc123"),
    )
    .unwrap();
    assert_eq!(retrieved.status, "completed");
    assert_eq!(
        retrieved.request_id().unwrap().as_str(),
        "req_vsfb_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(
        retrieve_request.path(),
        "/v1/vector_stores/vs_abc123/file_batches/vsfb_abc123"
    );

    let cancelled: VectorStoreFileBatch = block_on(
        client
            .vector_stores()
            .file_batches("vs_abc123")
            .cancel("vsfb_abc123"),
    )
    .unwrap();
    assert_eq!(cancelled.status, "cancelling");
    assert_eq!(cancelled.request_id().unwrap().as_str(), "req_vsfb_cancel");
    let cancel_request = mock.first_request();
    assert_eq!(cancel_request.method(), HttpMethod::Post);
    assert_eq!(
        cancel_request.path(),
        "/v1/vector_stores/vs_abc123/file_batches/vsfb_abc123/cancel"
    );
    assert!(cancel_request.body().is_none());

    let files: VectorStoreFilePage = block_on(
        client
            .vector_stores()
            .file_batches("vs_abc123")
            .list_files("vsfb_abc123"),
    )
    .unwrap();
    assert_eq!(files.data[0].id, "file-abc123");
    assert_eq!(files.request_id().unwrap().as_str(), "req_vsfb_files");
    let list_files_request = mock.first_request();
    assert_eq!(list_files_request.method(), HttpMethod::Get);
    assert_eq!(
        list_files_request.path(),
        "/v1/vector_stores/vs_abc123/file_batches/vsfb_abc123/files"
    );
}

#[test]
fn vector_store_file_builders_and_path_methods_reject_missing_required_values() {
    let missing_file_id = CreateVectorStoreFileRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_file_id.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_attributes = ModifyVectorStoreFileRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_attributes.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let invalid_attribute_name = ModifyVectorStoreFileRequest::builder()
        .attribute("", json!("refunds"))
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_attribute_name.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_attribute = ModifyVectorStoreFileRequest::builder()
        .attribute("section", json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(
        null_attribute.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_batch_file_id = CreateVectorStoreFileBatchRequest::builder()
        .file_id("")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_batch_file_id.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let list_error = block_on(client.vector_stores().files("").list()).unwrap_err();
    assert!(matches!(list_error.kind(), ErrorKind::InvalidConfig { .. }));

    let modify_error = block_on(
        client.vector_stores().files("vs_abc123").modify(
            "",
            ModifyVectorStoreFileRequest::builder()
                .attribute("section", json!("refunds"))
                .build()
                .unwrap(),
        ),
    )
    .unwrap_err();
    assert!(matches!(
        modify_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

fn vector_store_file_json(file_id: &str, status: &str) -> serde_json::Value {
    json!({
        "id": file_id,
        "object": "vector_store.file",
        "created_at": 1711471534,
        "vector_store_id": "vs_abc123",
        "status": status,
        "last_error": null,
        "usage_bytes": 42,
        "chunking_strategy": {
            "type": "auto"
        }
    })
}

fn vector_store_json(vector_store_id: &str, status: &str) -> serde_json::Value {
    json!({
        "id": vector_store_id,
        "object": "vector_store",
        "created_at": 1711471533,
        "name": "Updated docs",
        "bytes": 42,
        "file_counts": {
            "in_progress": 0,
            "completed": 1,
            "failed": 0,
            "cancelled": 0,
            "total": 1
        },
        "status": status,
        "metadata": {
            "team": "support"
        },
        "expires_after": {
            "anchor": "last_active_at",
            "days": 7
        }
    })
}

fn vector_store_file_batch_json(batch_id: &str, status: &str) -> serde_json::Value {
    json!({
        "id": batch_id,
        "object": "vector_store.file_batch",
        "created_at": 1711471535,
        "vector_store_id": "vs_abc123",
        "status": status,
        "file_counts": {
            "in_progress": 0,
            "completed": 2,
            "failed": 0,
            "cancelled": 0,
            "total": 2
        }
    })
}

#[test]
fn batches_create_posts_json_to_v1_batches_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_batch_create")],
        json!({
            "id": "batch_abc123",
            "object": "batch",
            "endpoint": "/v1/responses",
            "errors": null,
            "input_file_id": "file-abc123",
            "completion_window": "24h",
            "status": "validating",
            "output_file_id": null,
            "error_file_id": null,
            "created_at": 1711471533,
            "in_progress_at": null,
            "expires_at": 1711557933,
            "finalizing_at": null,
            "completed_at": null,
            "failed_at": null,
            "expired_at": null,
            "cancelling_at": null,
            "cancelled_at": null,
            "request_counts": {
                "total": 0,
                "completed": 0,
                "failed": 0
            },
            "metadata": {
                "job": "nightly-eval"
            }
        }),
    );
    let client = client_with(mock.clone());

    let batch: Batch = block_on(
        client.batches().create(
            CreateBatchRequest::builder()
                .input_file_id("file-abc123")
                .endpoint("/v1/responses")
                .completion_window("24h")
                .metadata("job", "nightly-eval")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(batch.id, "batch_abc123");
    assert_eq!(batch.object, "batch");
    assert_eq!(batch.endpoint, "/v1/responses");
    assert_eq!(batch.input_file_id, "file-abc123");
    assert_eq!(batch.completion_window, "24h");
    assert_eq!(batch.status, "validating");
    assert_eq!(batch.request_counts.total, 0);
    assert_eq!(batch.metadata["job"], "nightly-eval");
    assert_eq!(batch.request_id().unwrap().as_str(), "req_batch_create");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/batches");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "input_file_id": "file-abc123",
            "endpoint": "/v1/responses",
            "completion_window": "24h",
            "metadata": {
                "job": "nightly-eval"
            }
        })
    );
}

#[test]
fn batches_list_retrieve_and_cancel_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_batch_cancel")],
        json!({
            "id": "batch_abc123",
            "object": "batch",
            "endpoint": "/v1/responses",
            "errors": null,
            "input_file_id": "file-abc123",
            "completion_window": "24h",
            "status": "cancelling",
            "created_at": 1711471533,
            "request_counts": {
                "total": 10,
                "completed": 4,
                "failed": 1
            }
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_batch_retrieve")],
        json!({
            "id": "batch_abc123",
            "object": "batch",
            "endpoint": "/v1/responses",
            "errors": null,
            "input_file_id": "file-abc123",
            "completion_window": "24h",
            "status": "completed",
            "output_file_id": "file-output",
            "created_at": 1711471533,
            "completed_at": 1711557933,
            "request_counts": {
                "total": 10,
                "completed": 9,
                "failed": 1
            }
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_batch_list")],
        json!({
            "object": "list",
            "data": [
                {
                    "id": "batch_abc123",
                    "object": "batch",
                    "endpoint": "/v1/responses",
                    "errors": null,
                    "input_file_id": "file-abc123",
                    "completion_window": "24h",
                    "status": "completed",
                    "created_at": 1711471533,
                    "request_counts": {
                        "total": 10,
                        "completed": 9,
                        "failed": 1
                    }
                }
            ],
            "first_id": "batch_abc123",
            "last_id": "batch_abc123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: BatchListPage = block_on(client.batches().list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.request_id().unwrap().as_str(), "req_batch_list");
    assert_eq!(page.data[0].id, "batch_abc123");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/batches");

    let retrieved: Batch = block_on(client.batches().retrieve("batch_abc123")).unwrap();
    assert_eq!(retrieved.status, "completed");
    assert_eq!(retrieved.output_file_id.as_deref(), Some("file-output"));
    assert_eq!(
        retrieved.request_id().unwrap().as_str(),
        "req_batch_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(retrieve_request.path(), "/v1/batches/batch_abc123");

    let cancelled: Batch = block_on(client.batches().cancel("batch_abc123")).unwrap();
    assert_eq!(cancelled.status, "cancelling");
    assert_eq!(cancelled.request_id().unwrap().as_str(), "req_batch_cancel");
    let cancel_request = mock.first_request();
    assert_eq!(cancel_request.method(), HttpMethod::Post);
    assert_eq!(cancel_request.path(), "/v1/batches/batch_abc123/cancel");
    assert!(cancel_request.body().is_none());
}

#[test]
fn batch_builders_and_path_methods_reject_missing_required_values() {
    let missing_input_file = CreateBatchRequest::builder()
        .endpoint("/v1/responses")
        .completion_window("24h")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_input_file.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_endpoint = CreateBatchRequest::builder()
        .input_file_id("file-abc123")
        .completion_window("24h")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_endpoint.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let retrieve_error = block_on(client.batches().retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn fine_tuning_jobs_create_posts_json_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_ft_create")],
        json!({
            "id": "ftjob-abc123",
            "object": "fine_tuning.job",
            "model": "gpt-4o-mini",
            "created_at": 1721764800,
            "fine_tuned_model": null,
            "organization_id": "org_123",
            "result_files": [],
            "status": "validating_files",
            "validation_file": "file-valid",
            "training_file": "file-train",
            "hyperparameters": {
                "n_epochs": 3
            },
            "trained_tokens": null,
            "error": null,
            "estimated_finish": null,
            "integrations": [],
            "seed": 42,
            "metadata": {
                "team": "search"
            },
            "method": {
                "type": "supervised"
            }
        }),
    );
    let client = client_with(mock.clone());

    let job: FineTuningJob = block_on(
        client.fine_tuning().jobs().create(
            CreateFineTuningJobRequest::builder()
                .model("gpt-4o-mini")
                .training_file("file-train")
                .validation_file("file-valid")
                .suffix("classifier")
                .seed(42)
                .metadata("team", "search")
                .extra("method", json!({"type": "supervised"}))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(job.id, "ftjob-abc123");
    assert_eq!(job.object, "fine_tuning.job");
    assert_eq!(job.model, "gpt-4o-mini");
    assert_eq!(job.status, "validating_files");
    assert_eq!(job.training_file, "file-train");
    assert_eq!(job.validation_file.as_deref(), Some("file-valid"));
    assert_eq!(job.metadata["team"], "search");
    assert_eq!(job.request_id().unwrap().as_str(), "req_ft_create");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/fine_tuning/jobs");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-4o-mini",
            "training_file": "file-train",
            "validation_file": "file-valid",
            "suffix": "classifier",
            "seed": 42,
            "metadata": {
                "team": "search"
            },
            "method": {
                "type": "supervised"
            }
        })
    );
}

#[test]
fn fine_tuning_alpha_graders_validate_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_grader_validate")],
        json!({
            "grader": {
                "type": "string_check",
                "name": "Example string check grader",
                "input": "{{sample.output_text}}",
                "reference": "{{item.label}}",
                "operation": "eq"
            }
        }),
    );
    let client = client_with(mock.clone());

    let request = ValidateFineTuningGraderRequest::builder()
        .grader(json!({
            "type": "string_check",
            "name": "Example string check grader",
            "input": "{{sample.output_text}}",
            "reference": "{{item.label}}",
            "operation": "eq"
        }))
        .build()
        .unwrap();
    let validation: FineTuningGraderValidation =
        block_on(client.fine_tuning().alpha().graders().validate(request)).unwrap();

    assert_eq!(validation.grader["type"], "string_check");
    assert_eq!(
        validation.request_id().unwrap().as_str(),
        "req_grader_validate"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/fine_tuning/alpha/graders/validate");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "grader": {
                "type": "string_check",
                "name": "Example string check grader",
                "input": "{{sample.output_text}}",
                "reference": "{{item.label}}",
                "operation": "eq"
            }
        })
    );

    let missing_grader = ValidateFineTuningGraderRequest::builder()
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_grader.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let null_grader = ValidateFineTuningGraderRequest::builder()
        .grader(serde_json::Value::Null)
        .build()
        .unwrap_err();
    assert!(matches!(
        null_grader.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn fine_tuning_alpha_graders_run_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_grader_run")],
        json!({
            "reward": 1.0,
            "metadata": {
                "name": "Example string check grader",
                "type": "string_check",
                "errors": {},
                "execution_time": 0.25,
                "scores": {},
                "token_usage": null,
                "sampled_model_name": null
            },
            "sub_rewards": {},
            "model_grader_token_usage_per_model": {}
        }),
    );
    let client = client_with(mock.clone());

    let request = RunFineTuningGraderRequest::builder()
        .grader(json!({
            "type": "string_check",
            "name": "Example string check grader",
            "input": "{{sample.output_text}}",
            "reference": "{{item.label}}",
            "operation": "eq"
        }))
        .item(json!({
            "label": "pass"
        }))
        .model_sample("pass")
        .build()
        .unwrap();
    let run: FineTuningGraderRun =
        block_on(client.fine_tuning().alpha().graders().run(request)).unwrap();

    assert_eq!(run.reward, 1.0);
    assert_eq!(run.metadata["type"], "string_check");
    assert_eq!(run.request_id().unwrap().as_str(), "req_grader_run");
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/fine_tuning/alpha/graders/run");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "grader": {
                "type": "string_check",
                "name": "Example string check grader",
                "input": "{{sample.output_text}}",
                "reference": "{{item.label}}",
                "operation": "eq"
            },
            "item": {
                "label": "pass"
            },
            "model_sample": "pass"
        })
    );

    let missing_grader = RunFineTuningGraderRequest::builder()
        .model_sample("pass")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_grader.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let missing_sample = RunFineTuningGraderRequest::builder()
        .grader(json!({"type": "string_check"}))
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_sample.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn fine_tuning_jobs_list_retrieve_events_checkpoints_and_state_changes_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_ft_resume")],
        fine_tuning_job_json("ftjob-abc123", "running"),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_ft_pause")],
        fine_tuning_job_json("ftjob-abc123", "paused"),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_ft_cancel")],
        fine_tuning_job_json("ftjob-abc123", "cancelled"),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_ft_checkpoints")],
        json!({
            "object": "list",
            "data": [
                {
                    "id": "ftckpt_abc123",
                    "object": "fine_tuning.job.checkpoint",
                    "created_at": 1721764900,
                    "fine_tuned_model_checkpoint": "ft:gpt-4o-mini:org:suffix:abc123:ckpt-step-10",
                    "fine_tuning_job_id": "ftjob-abc123",
                    "step_number": 10,
                    "metrics": {
                        "train_loss": 0.42
                    }
                }
            ],
            "first_id": "ftckpt_abc123",
            "last_id": "ftckpt_abc123",
            "has_more": false
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_ft_events")],
        json!({
            "object": "list",
            "data": [
                {
                    "id": "ftevent_abc123",
                    "object": "fine_tuning.job.event",
                    "created_at": 1721764860,
                    "level": "info",
                    "message": "Fine-tuning job started",
                    "type": "message"
                }
            ],
            "first_id": "ftevent_abc123",
            "last_id": "ftevent_abc123",
            "has_more": false
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_ft_retrieve")],
        fine_tuning_job_json("ftjob-abc123", "running"),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_ft_list")],
        json!({
            "object": "list",
            "data": [
                fine_tuning_job_json("ftjob-abc123", "running")
            ],
            "first_id": "ftjob-abc123",
            "last_id": "ftjob-abc123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: FineTuningJobPage = block_on(client.fine_tuning().jobs().list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "ftjob-abc123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_ft_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/fine_tuning/jobs");

    let retrieved = block_on(client.fine_tuning().jobs().retrieve("ftjob-abc123")).unwrap();
    assert_eq!(retrieved.status, "running");
    assert_eq!(retrieved.request_id().unwrap().as_str(), "req_ft_retrieve");
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(retrieve_request.path(), "/v1/fine_tuning/jobs/ftjob-abc123");

    let events: FineTuningEventPage =
        block_on(client.fine_tuning().jobs().list_events("ftjob-abc123")).unwrap();
    assert_eq!(events.data[0].message, "Fine-tuning job started");
    assert_eq!(events.request_id().unwrap().as_str(), "req_ft_events");
    let events_request = mock.first_request();
    assert_eq!(events_request.method(), HttpMethod::Get);
    assert_eq!(
        events_request.path(),
        "/v1/fine_tuning/jobs/ftjob-abc123/events"
    );

    let checkpoints: FineTuningCheckpointPage =
        block_on(client.fine_tuning().jobs().list_checkpoints("ftjob-abc123")).unwrap();
    assert_eq!(checkpoints.data[0].step_number, 10);
    assert_eq!(
        checkpoints.request_id().unwrap().as_str(),
        "req_ft_checkpoints"
    );
    let checkpoints_request = mock.first_request();
    assert_eq!(checkpoints_request.method(), HttpMethod::Get);
    assert_eq!(
        checkpoints_request.path(),
        "/v1/fine_tuning/jobs/ftjob-abc123/checkpoints"
    );

    let cancelled = block_on(client.fine_tuning().jobs().cancel("ftjob-abc123")).unwrap();
    assert_eq!(cancelled.status, "cancelled");
    assert_eq!(cancelled.request_id().unwrap().as_str(), "req_ft_cancel");
    let cancel_request = mock.first_request();
    assert_eq!(cancel_request.method(), HttpMethod::Post);
    assert_eq!(
        cancel_request.path(),
        "/v1/fine_tuning/jobs/ftjob-abc123/cancel"
    );
    assert!(cancel_request.body().is_none());

    let paused = block_on(client.fine_tuning().jobs().pause("ftjob-abc123")).unwrap();
    assert_eq!(paused.status, "paused");
    assert_eq!(paused.request_id().unwrap().as_str(), "req_ft_pause");
    let pause_request = mock.first_request();
    assert_eq!(pause_request.method(), HttpMethod::Post);
    assert_eq!(
        pause_request.path(),
        "/v1/fine_tuning/jobs/ftjob-abc123/pause"
    );

    let resumed = block_on(client.fine_tuning().jobs().resume("ftjob-abc123")).unwrap();
    assert_eq!(resumed.status, "running");
    assert_eq!(resumed.request_id().unwrap().as_str(), "req_ft_resume");
    let resume_request = mock.first_request();
    assert_eq!(resume_request.method(), HttpMethod::Post);
    assert_eq!(
        resume_request.path(),
        "/v1/fine_tuning/jobs/ftjob-abc123/resume"
    );
}

#[test]
fn fine_tuning_checkpoint_permissions_use_documented_paths() {
    let checkpoint = "ft:gpt-4o-mini-2024-07-18:org:weather:B7R9VjQd";
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_perm_delete")],
        json!({
            "id": "cp_perm_123",
            "object": "checkpoint.permission",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_perm_retrieve")],
        json!({
            "object": "list",
            "data": [
                fine_tuning_checkpoint_permission_json("cp_perm_123")
            ],
            "first_id": "cp_perm_123",
            "last_id": "cp_perm_123",
            "has_more": false
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_perm_list")],
        json!({
            "object": "list",
            "data": [
                fine_tuning_checkpoint_permission_json("cp_perm_123")
            ],
            "first_id": "cp_perm_123",
            "last_id": "cp_perm_123",
            "has_more": false
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_perm_create")],
        json!({
            "object": "list",
            "data": [
                fine_tuning_checkpoint_permission_json("cp_perm_123")
            ],
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let created: FineTuningCheckpointPermissionPage = block_on(
        client
            .fine_tuning()
            .checkpoints()
            .permissions(checkpoint)
            .create(["proj_123"]),
    )
    .unwrap();
    assert_eq!(created.data[0].project_id, "proj_123");
    assert_eq!(created.request_id().unwrap().as_str(), "req_perm_create");
    let create_request = mock.first_request();
    assert_eq!(create_request.method(), HttpMethod::Post);
    assert_eq!(
        create_request.path(),
        "/v1/fine_tuning/checkpoints/ft:gpt-4o-mini-2024-07-18:org:weather:B7R9VjQd/permissions"
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(create_request.body().unwrap()).unwrap(),
        json!({"project_ids":["proj_123"]})
    );

    let page: FineTuningCheckpointPermissionPage = block_on(
        client
            .fine_tuning()
            .checkpoints()
            .permissions(checkpoint)
            .list(),
    )
    .unwrap();
    assert_eq!(page.data[0].id, "cp_perm_123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_perm_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(
        list_request.path(),
        "/v1/fine_tuning/checkpoints/ft:gpt-4o-mini-2024-07-18:org:weather:B7R9VjQd/permissions"
    );

    let retrieved: FineTuningCheckpointPermissionPage = block_on(
        client
            .fine_tuning()
            .checkpoints()
            .permissions(checkpoint)
            .retrieve(),
    )
    .unwrap();
    assert_eq!(retrieved.data[0].project_id, "proj_123");
    assert_eq!(
        retrieved.request_id().unwrap().as_str(),
        "req_perm_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(
        retrieve_request.path(),
        "/v1/fine_tuning/checkpoints/ft:gpt-4o-mini-2024-07-18:org:weather:B7R9VjQd/permissions"
    );

    let deleted: FineTuningCheckpointPermissionDeletion = block_on(
        client
            .fine_tuning()
            .checkpoints()
            .permissions(checkpoint)
            .delete("cp_perm_123"),
    )
    .unwrap();
    assert_eq!(deleted.id, "cp_perm_123");
    assert!(deleted.deleted);
    assert_eq!(deleted.request_id().unwrap().as_str(), "req_perm_delete");
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(
        delete_request.path(),
        "/v1/fine_tuning/checkpoints/ft:gpt-4o-mini-2024-07-18:org:weather:B7R9VjQd/permissions/cp_perm_123"
    );
}

#[test]
fn fine_tuning_job_builders_and_path_methods_reject_missing_required_values() {
    let missing_model = CreateFineTuningJobRequest::builder()
        .training_file("file-train")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_model.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_training_file = CreateFineTuningJobRequest::builder()
        .model("gpt-4o-mini")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_training_file.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_metadata = CreateFineTuningJobRequest::builder()
        .model("gpt-4o-mini")
        .training_file("file-train")
        .metadata("", "search")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_metadata.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let retrieve_error = block_on(client.fine_tuning().jobs().retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let checkpoint_error =
        block_on(client.fine_tuning().checkpoints().permissions("").list()).unwrap_err();
    assert!(matches!(
        checkpoint_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let permission_error = block_on(
        client
            .fine_tuning()
            .checkpoints()
            .permissions("ft:model")
            .delete(""),
    )
    .unwrap_err();
    assert!(matches!(
        permission_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

fn fine_tuning_checkpoint_permission_json(id: &str) -> serde_json::Value {
    json!({
        "id": id,
        "object": "checkpoint.permission",
        "created_at": 1721765000,
        "project_id": "proj_123"
    })
}

fn fine_tuning_job_json(id: &str, status: &str) -> serde_json::Value {
    json!({
        "id": id,
        "object": "fine_tuning.job",
        "model": "gpt-4o-mini",
        "created_at": 1721764800,
        "fine_tuned_model": null,
        "organization_id": "org_123",
        "result_files": [],
        "status": status,
        "validation_file": null,
        "training_file": "file-train",
        "hyperparameters": {},
        "trained_tokens": 128,
        "error": null,
        "estimated_finish": null,
        "integrations": [],
        "seed": 42,
        "metadata": {},
        "method": {
            "type": "supervised"
        }
    })
}

#[test]
fn images_generate_posts_json_to_v1_images_generations_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_image")],
        json!({
            "created": 1713833628,
            "background": "opaque",
            "output_format": "png",
            "quality": "high",
            "size": "1024x1024",
            "data": [
                {
                    "b64_json": "aW1hZ2UtYnl0ZXM=",
                    "revised_prompt": "A watercolor robot reading a book"
                }
            ],
            "usage": {
                "input_tokens": 12,
                "output_tokens": 100,
                "total_tokens": 112,
                "input_tokens_details": {
                    "text_tokens": 12,
                    "image_tokens": 0
                },
                "output_tokens_details": {
                    "text_tokens": 0,
                    "image_tokens": 100
                }
            }
        }),
    );
    let client = client_with(mock.clone());

    let response: ImagesResponse = block_on(
        client.images().generate(
            CreateImageRequest::builder()
                .model("gpt-image-1")
                .prompt("A watercolor robot reading a book")
                .background("opaque")
                .moderation("low")
                .output_format("png")
                .output_compression(80)
                .quality("high")
                .size("1024x1024")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(response.created, 1713833628);
    assert_eq!(response.background.as_deref(), Some("opaque"));
    assert_eq!(response.output_format.as_deref(), Some("png"));
    assert_eq!(response.quality.as_deref(), Some("high"));
    assert_eq!(response.size.as_deref(), Some("1024x1024"));
    assert_eq!(response.request_id().unwrap().as_str(), "req_image");
    assert_eq!(
        response.data[0].b64_json.as_deref(),
        Some("aW1hZ2UtYnl0ZXM=")
    );
    assert_eq!(
        response.data[0].revised_prompt.as_deref(),
        Some("A watercolor robot reading a book")
    );
    let usage = response.usage.unwrap();
    assert_eq!(usage.input_tokens, 12);
    assert_eq!(usage.output_tokens, 100);
    assert_eq!(usage.total_tokens, 112);
    assert_eq!(usage.input_tokens_details.text_tokens, Some(12));
    assert_eq!(usage.output_tokens_details.image_tokens, Some(100));

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/images/generations");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-image-1",
            "prompt": "A watercolor robot reading a book",
            "background": "opaque",
            "moderation": "low",
            "output_format": "png",
            "output_compression": 80,
            "quality": "high",
            "size": "1024x1024"
        })
    );
}

#[test]
fn image_generation_builder_rejects_missing_and_empty_prompt() {
    let missing_prompt = CreateImageRequest::builder()
        .model("gpt-image-1")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_prompt.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_prompt = CreateImageRequest::builder()
        .prompt("")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_prompt.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let image_count_above_documented_maximum = CreateImageRequest::builder()
        .prompt("A watercolor robot reading a book")
        .n(11)
        .build()
        .unwrap_err();
    assert!(matches!(
        image_count_above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let output_compression_above_documented_maximum = CreateImageRequest::builder()
        .prompt("A watercolor robot reading a book")
        .output_compression(101)
        .build()
        .unwrap_err();
    assert!(matches!(
        output_compression_above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn images_edit_posts_json_to_v1_images_edits_for_referenced_images() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_image_edit")],
        json!({
            "created": 1713833629,
            "data": [
                {
                    "b64_json": "ZWRpdGVkLWltYWdl"
                }
            ]
        }),
    );
    let client = client_with(mock.clone());

    let response: ImagesResponse = block_on(
        client.images().edit(
            CreateImageEditRequest::builder()
                .model("gpt-image-1")
                .image(ImageInput::file_id("file-image-123"))
                .image(ImageInput::image_url("https://example.com/source.png"))
                .prompt("Add a red scarf")
                .size("1024x1024")
                .background("transparent")
                .input_fidelity("high")
                .moderation("auto")
                .output_compression(70)
                .quality("high")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(response.created, 1713833629);
    assert_eq!(response.request_id().unwrap().as_str(), "req_image_edit");
    assert_eq!(
        response.data[0].b64_json.as_deref(),
        Some("ZWRpdGVkLWltYWdl")
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/images/edits");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-image-1",
            "images": [
                {"file_id": "file-image-123"},
                {"image_url": "https://example.com/source.png"}
            ],
            "prompt": "Add a red scarf",
            "size": "1024x1024",
            "background": "transparent",
            "input_fidelity": "high",
            "moderation": "auto",
            "output_compression": 70,
            "quality": "high"
        })
    );
}

#[test]
fn images_variation_posts_multipart_stream_to_v1_images_variations() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_image_variation")],
        json!({
            "created": 1713833630,
            "data": [
                {
                    "url": "https://example.com/variation.png"
                }
            ]
        }),
    );
    let client = client_with(mock.clone());

    let response: ImagesResponse = block_on(
        client.images().variation(
            CreateImageVariationRequest::builder()
                .image(
                    ImageUpload::from_bytes("source.png", Bytes::from_static(b"png-bytes"))
                        .unwrap()
                        .content_type("image/png")
                        .unwrap(),
                )
                .model("dall-e-2")
                .n(2)
                .size("1024x1024")
                .response_format("url")
                .user("user-123")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(response.created, 1713833630);
    assert_eq!(
        response.request_id().unwrap().as_str(),
        "req_image_variation"
    );
    assert_eq!(
        response.data[0].url.as_deref(),
        Some("https://example.com/variation.png")
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/images/variations");
    let content_type = request.header("content-type").unwrap();
    assert!(content_type.starts_with("multipart/form-data; boundary="));
    assert!(request.body_is_stream());

    let body = String::from_utf8(collect_request_body(request).to_vec()).unwrap();
    assert!(body.contains("Content-Disposition: form-data; name=\"model\""));
    assert!(body.contains("dall-e-2"));
    assert!(body.contains("Content-Disposition: form-data; name=\"n\""));
    assert!(body.contains("\r\n2\r\n"));
    assert!(body.contains("Content-Disposition: form-data; name=\"size\""));
    assert!(body.contains("1024x1024"));
    assert!(body.contains("Content-Disposition: form-data; name=\"response_format\""));
    assert!(body.contains("url"));
    assert!(body.contains("Content-Disposition: form-data; name=\"user\""));
    assert!(body.contains("user-123"));
    assert!(
        body.contains("Content-Disposition: form-data; name=\"image\"; filename=\"source.png\"")
    );
    assert!(body.contains("Content-Type: image/png"));
    assert!(body.contains("png-bytes"));
}

#[test]
fn image_edit_and_variation_builders_reject_missing_required_fields() {
    let missing_edit_image = CreateImageEditRequest::builder()
        .prompt("Add a scarf")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_edit_image.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_edit_prompt = CreateImageEditRequest::builder()
        .image(ImageInput::file_id("file-image-123"))
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_edit_prompt.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let edit_output_compression_above_documented_maximum = CreateImageEditRequest::builder()
        .image(ImageInput::file_id("file-image-123"))
        .prompt("Add a red scarf")
        .output_compression(101)
        .build()
        .unwrap_err();
    assert!(matches!(
        edit_output_compression_above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let edit_n_above_documented_maximum = CreateImageEditRequest::builder()
        .image(ImageInput::file_id("file-image-123"))
        .prompt("Add a red scarf")
        .n(11)
        .build()
        .unwrap_err();
    assert!(matches!(
        edit_n_above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_variation_image = CreateImageVariationRequest::builder()
        .model("dall-e-2")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_variation_image.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let variation_n_above_documented_maximum = CreateImageVariationRequest::builder()
        .image(
            ImageUpload::from_bytes("source.png", Bytes::from_static(b"png-bytes"))
                .unwrap()
                .content_type("image/png")
                .unwrap(),
        )
        .n(11)
        .build()
        .unwrap_err();
    assert!(matches!(
        variation_n_above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_image_upload =
        ImageUpload::from_bytes("", Bytes::from_static(b"png-bytes")).unwrap_err();
    assert!(matches!(
        empty_image_upload.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn audio_speech_create_posts_json_and_streams_audio_response() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[
            ("x-request-id", "req_speech"),
            ("content-type", "audio/mpeg"),
        ],
        Bytes::from_static(b"mp3-bytes"),
    );
    let client = client_with(mock.clone());

    let speech: AudioSpeechResponse = block_on(
        client.audio().speech().create(
            CreateSpeechRequest::builder()
                .model("gpt-4o-mini-tts")
                .input("Hello from the SDK")
                .voice("alloy")
                .response_format("mp3")
                .speed(1.1)
                .stream_format("sse")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(speech.request_id().unwrap().as_str(), "req_speech");
    assert_eq!(speech.content_type().unwrap(), "audio/mpeg");
    assert_eq!(&collect_body_stream(speech.into_stream())[..], b"mp3-bytes");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/audio/speech");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-4o-mini-tts",
            "input": "Hello from the SDK",
            "voice": "alloy",
            "response_format": "mp3",
            "speed": 1.1,
            "stream_format": "sse"
        })
    );
}

#[test]
fn audio_transcriptions_and_translations_post_multipart_and_parse_text() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_translation")],
        json!({
            "text": "Hello world"
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_transcription")],
        json!({
            "text": "Bonjour le monde",
            "language": "fr",
            "duration": 1.5
        }),
    );
    let client = client_with(mock.clone());

    let transcription: AudioTranscription = block_on(
        client.audio().transcriptions().create(
            CreateTranscriptionRequest::builder()
                .file(
                    AudioUpload::from_bytes("speech.mp3", Bytes::from_static(b"audio-bytes"))
                        .unwrap(),
                )
                .model("gpt-4o-transcribe")
                .language("fr")
                .response_format("json")
                .temperature(0.0)
                .include_logprobs()
                .timestamp_granularity("word")
                .chunking_strategy_auto()
                .known_speaker_name("agent")
                .known_speaker_reference("data:audio/wav;base64,AAAA")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(transcription.text, "Bonjour le monde");
    assert_eq!(
        transcription.request_id().unwrap().as_str(),
        "req_transcription"
    );
    assert_eq!(transcription.extra["language"], "fr");
    assert_eq!(transcription.extra["duration"], 1.5);

    let transcription_request = mock.first_request();
    assert_eq!(transcription_request.method(), HttpMethod::Post);
    assert_eq!(transcription_request.path(), "/v1/audio/transcriptions");
    let transcription_content_type = transcription_request.header("content-type").unwrap();
    assert!(transcription_content_type.starts_with("multipart/form-data; boundary="));
    assert!(transcription_request.body_is_stream());
    let transcription_body =
        String::from_utf8(collect_request_body(transcription_request).to_vec()).unwrap();
    assert!(transcription_body.contains("Content-Disposition: form-data; name=\"model\""));
    assert!(transcription_body.contains("gpt-4o-transcribe"));
    assert!(transcription_body.contains("Content-Disposition: form-data; name=\"language\""));
    assert!(transcription_body.contains("fr"));
    assert!(transcription_body.contains("Content-Disposition: form-data; name=\"include[]\""));
    assert!(transcription_body.contains("logprobs"));
    assert!(transcription_body
        .contains("Content-Disposition: form-data; name=\"timestamp_granularities[]\""));
    assert!(transcription_body.contains("word"));
    assert!(
        transcription_body.contains("Content-Disposition: form-data; name=\"chunking_strategy\"")
    );
    assert!(transcription_body.contains("auto"));
    assert!(transcription_body
        .contains("Content-Disposition: form-data; name=\"known_speaker_names[]\""));
    assert!(transcription_body.contains("agent"));
    assert!(transcription_body
        .contains("Content-Disposition: form-data; name=\"known_speaker_references[]\""));
    assert!(transcription_body.contains("data:audio/wav;base64,AAAA"));
    assert!(transcription_body
        .contains("Content-Disposition: form-data; name=\"file\"; filename=\"speech.mp3\""));
    assert!(transcription_body.contains("audio-bytes"));

    let translation: AudioTranslation = block_on(
        client.audio().translations().create(
            CreateTranslationRequest::builder()
                .file(
                    AudioUpload::from_bytes("speech.mp3", Bytes::from_static(b"audio-bytes"))
                        .unwrap(),
                )
                .model("whisper-1")
                .prompt("Translate literally")
                .response_format("json")
                .temperature(0.0)
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(translation.text, "Hello world");
    assert_eq!(
        translation.request_id().unwrap().as_str(),
        "req_translation"
    );

    let translation_request = mock.first_request();
    assert_eq!(translation_request.method(), HttpMethod::Post);
    assert_eq!(translation_request.path(), "/v1/audio/translations");
    let translation_body =
        String::from_utf8(collect_request_body(translation_request).to_vec()).unwrap();
    assert!(translation_body.contains("Content-Disposition: form-data; name=\"prompt\""));
    assert!(translation_body.contains("Translate literally"));
}

#[test]
fn audio_voice_consents_create_posts_multipart_recording() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_voice_consent_create")],
        audio_voice_consent_json("cons_1234"),
    );
    let client = client_with(mock.clone());

    let consent: AudioVoiceConsent = block_on(
        client.audio().voice_consents().create(
            CreateVoiceConsentRequest::builder()
                .name("John Doe")
                .language("en-US")
                .recording(
                    AudioUpload::from_bytes("consent.wav", Bytes::from_static(b"wav-bytes"))
                        .unwrap()
                        .content_type("audio/x-wav")
                        .unwrap(),
                )
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(consent.id, "cons_1234");
    assert_eq!(
        consent.request_id().unwrap().as_str(),
        "req_voice_consent_create"
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/audio/voice_consents");
    let content_type = request.header("content-type").unwrap();
    assert!(content_type.starts_with("multipart/form-data; boundary="));
    assert!(request.body_is_stream());
    let body = String::from_utf8(collect_request_body(request).to_vec()).unwrap();
    assert!(body.contains("Content-Disposition: form-data; name=\"name\""));
    assert!(body.contains("John Doe"));
    assert!(body.contains("Content-Disposition: form-data; name=\"language\""));
    assert!(body.contains("en-US"));
    assert!(body
        .contains("Content-Disposition: form-data; name=\"recording\"; filename=\"consent.wav\""));
    assert!(body.contains("Content-Type: audio/x-wav"));
    assert!(body.contains("wav-bytes"));
}

#[test]
fn audio_voices_create_posts_multipart_audio_sample() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_voice_create")],
        json!({
            "object": "audio.voice",
            "id": "voice_123abc",
            "name": "My new voice",
            "created_at": 1734220800
        }),
    );
    let client = client_with(mock.clone());

    let voice: AudioVoice = block_on(
        client.audio().voices().create(
            CreateVoiceRequest::builder()
                .name("My new voice")
                .consent("cons_1234")
                .audio_sample(
                    AudioUpload::from_bytes("sample.wav", Bytes::from_static(b"sample-bytes"))
                        .unwrap()
                        .content_type("audio/x-wav")
                        .unwrap(),
                )
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(voice.id, "voice_123abc");
    assert_eq!(voice.name, "My new voice");
    assert_eq!(voice.request_id().unwrap().as_str(), "req_voice_create");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/audio/voices");
    let content_type = request.header("content-type").unwrap();
    assert!(content_type.starts_with("multipart/form-data; boundary="));
    assert!(request.body_is_stream());
    let body = String::from_utf8(collect_request_body(request).to_vec()).unwrap();
    assert!(body.contains("Content-Disposition: form-data; name=\"name\""));
    assert!(body.contains("My new voice"));
    assert!(body.contains("Content-Disposition: form-data; name=\"consent\""));
    assert!(body.contains("cons_1234"));
    assert!(body.contains(
        "Content-Disposition: form-data; name=\"audio_sample\"; filename=\"sample.wav\""
    ));
    assert!(body.contains("Content-Type: audio/x-wav"));
    assert!(body.contains("sample-bytes"));
}

#[test]
fn audio_voice_consents_list_retrieve_and_delete_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_voice_consent_delete")],
        json!({
            "id": "cons_1234",
            "object": "audio.voice_consent",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_voice_consent_retrieve")],
        audio_voice_consent_json("cons_1234"),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_voice_consent_list")],
        json!({
            "object": "list",
            "data": [
                audio_voice_consent_json("cons_1234")
            ],
            "first_id": "cons_1234",
            "last_id": "cons_1234",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: AudioVoiceConsentPage = block_on(client.audio().voice_consents().list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "cons_1234");
    assert_eq!(
        page.request_id().unwrap().as_str(),
        "req_voice_consent_list"
    );
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/audio/voice_consents");

    let consent: AudioVoiceConsent =
        block_on(client.audio().voice_consents().retrieve("cons_1234")).unwrap();
    assert_eq!(consent.name, "John Doe");
    assert_eq!(consent.language, "en-US");
    assert_eq!(
        consent.request_id().unwrap().as_str(),
        "req_voice_consent_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(
        retrieve_request.path(),
        "/v1/audio/voice_consents/cons_1234"
    );

    let deletion: AudioVoiceConsentDeletion =
        block_on(client.audio().voice_consents().delete("cons_1234")).unwrap();
    assert_eq!(deletion.id, "cons_1234");
    assert!(deletion.deleted);
    assert_eq!(
        deletion.request_id().unwrap().as_str(),
        "req_voice_consent_delete"
    );
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(delete_request.path(), "/v1/audio/voice_consents/cons_1234");
}

#[test]
fn audio_voice_consents_list_with_query_parameters_uses_documented_filters() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_voice_consent_list_filtered")],
        json!({
            "object": "list",
            "data": [
                audio_voice_consent_json("cons_5678")
            ],
            "first_id": "cons_5678",
            "last_id": "cons_5678",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: AudioVoiceConsentPage = block_on(
        client.audio().voice_consents().list_with(
            AudioVoiceConsentListRequest::builder()
                .limit(20)
                .after("cons 1234")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(page.data[0].id, "cons_5678");
    assert_eq!(
        page.request_id().unwrap().as_str(),
        "req_voice_consent_list_filtered"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(
        request.path(),
        "/v1/audio/voice_consents?limit=20&after=cons%201234"
    );
    assert!(request.body().is_none());

    let zero_limit = AudioVoiceConsentListRequest::builder()
        .limit(0)
        .build()
        .unwrap_err();
    assert!(matches!(zero_limit.kind(), ErrorKind::InvalidConfig { .. }));
    let too_large_limit = AudioVoiceConsentListRequest::builder()
        .limit(101)
        .build()
        .unwrap_err();
    assert!(matches!(
        too_large_limit.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_after = AudioVoiceConsentListRequest::builder()
        .after(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_after.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn audio_voice_consents_update_posts_metadata_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_voice_consent_update")],
        json!({
            "object": "audio.voice_consent",
            "id": "cons_1234",
            "name": "Updated speaker",
            "language": "en-US",
            "created_at": 1734220800
        }),
    );
    let client = client_with(mock.clone());

    let consent: AudioVoiceConsent = block_on(
        client.audio().voice_consents().update(
            "cons_1234",
            UpdateVoiceConsentRequest::builder()
                .name("Updated speaker")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(consent.id, "cons_1234");
    assert_eq!(consent.name, "Updated speaker");
    assert_eq!(
        consent.request_id().unwrap().as_str(),
        "req_voice_consent_update"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/audio/voice_consents/cons_1234");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({"name":"Updated speaker"})
    );

    let missing_name = UpdateVoiceConsentRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_name.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_name = UpdateVoiceConsentRequest::builder()
        .name(" ")
        .build()
        .unwrap_err();
    assert!(matches!(empty_name.kind(), ErrorKind::InvalidConfig { .. }));
    let error = block_on(
        client.audio().voice_consents().update(
            "",
            UpdateVoiceConsentRequest::builder()
                .name("Updated speaker")
                .build()
                .unwrap(),
        ),
    )
    .unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

fn audio_voice_consent_json(id: &str) -> serde_json::Value {
    json!({
        "object": "audio.voice_consent",
        "id": id,
        "name": "John Doe",
        "language": "en-US",
        "created_at": 1734220800
    })
}

#[test]
fn audio_request_builders_reject_missing_required_fields() {
    let missing_speech_voice = CreateSpeechRequest::builder()
        .model("gpt-4o-mini-tts")
        .input("Hello")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_speech_voice.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let speech_input_over_documented_maximum = CreateSpeechRequest::builder()
        .model("gpt-4o-mini-tts")
        .input("a".repeat(4097))
        .voice("alloy")
        .build()
        .unwrap_err();
    assert!(matches!(
        speech_input_over_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let speech_instructions_over_documented_maximum = CreateSpeechRequest::builder()
        .model("gpt-4o-mini-tts")
        .input("Hello")
        .voice("alloy")
        .instructions("a".repeat(4097))
        .build()
        .unwrap_err();
    assert!(matches!(
        speech_instructions_over_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let speech_speed_below_documented_minimum = CreateSpeechRequest::builder()
        .model("gpt-4o-mini-tts")
        .input("Hello")
        .voice("alloy")
        .speed(0.24)
        .build()
        .unwrap_err();
    assert!(matches!(
        speech_speed_below_documented_minimum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let speech_speed_above_documented_maximum = CreateSpeechRequest::builder()
        .model("gpt-4o-mini-tts")
        .input("Hello")
        .voice("alloy")
        .speed(4.01)
        .build()
        .unwrap_err();
    assert!(matches!(
        speech_speed_above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_transcription_file = CreateTranscriptionRequest::builder()
        .model("gpt-4o-transcribe")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_transcription_file.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_timestamp_granularity = CreateTranscriptionRequest::builder()
        .file(AudioUpload::from_bytes("speech.mp3", Bytes::from_static(b"audio")).unwrap())
        .model("gpt-4o-transcribe")
        .timestamp_granularity(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_timestamp_granularity.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_known_speaker_name = CreateTranscriptionRequest::builder()
        .file(AudioUpload::from_bytes("speech.mp3", Bytes::from_static(b"audio")).unwrap())
        .model("gpt-4o-transcribe")
        .known_speaker_name(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_known_speaker_name.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let too_many_known_speakers = CreateTranscriptionRequest::builder()
        .file(AudioUpload::from_bytes("speech.mp3", Bytes::from_static(b"audio")).unwrap())
        .model("gpt-4o-transcribe")
        .known_speaker_names(["a", "b", "c", "d", "e"])
        .build()
        .unwrap_err();
    assert!(matches!(
        too_many_known_speakers.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_translation_model = CreateTranslationRequest::builder()
        .file(AudioUpload::from_bytes("speech.mp3", Bytes::from_static(b"audio")).unwrap())
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_translation_model.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_audio_filename =
        AudioUpload::from_bytes("", Bytes::from_static(b"audio")).unwrap_err();
    assert!(matches!(
        empty_audio_filename.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_voice_consent_recording = CreateVoiceConsentRequest::builder()
        .name("John Doe")
        .language("en-US")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_voice_consent_recording.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_voice_audio_sample = CreateVoiceRequest::builder()
        .name("My new voice")
        .consent("cons_1234")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_voice_audio_sample.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let retrieve_error = block_on(client.audio().voice_consents().retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn assistants_create_posts_json_with_beta_header_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_assistant_create")],
        json!(assistant_json("asst_abc123")),
    );
    let client = client_with(mock.clone());

    let assistant: Assistant = block_on(
        client.assistants().create(
            CreateAssistantRequest::builder()
                .model("gpt-4.1")
                .name("Support assistant")
                .description("Answers support questions")
                .instructions("Use the support knowledge base.")
                .tool(json!({"type": "file_search"}))
                .metadata("team", "support")
                .extra("temperature", json!(0.2))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(assistant.id, "asst_abc123");
    assert_eq!(assistant.object, "assistant");
    assert_eq!(assistant.model, "gpt-4.1");
    assert_eq!(assistant.name.as_deref(), Some("Support assistant"));
    assert_eq!(assistant.tools[0]["type"], "file_search");
    assert_eq!(assistant.metadata["team"], "support");
    assert_eq!(
        assistant.request_id().unwrap().as_str(),
        "req_assistant_create"
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/assistants");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(request.header("openai-beta"), Some("assistants=v2"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-4.1",
            "name": "Support assistant",
            "description": "Answers support questions",
            "instructions": "Use the support knowledge base.",
            "tools": [
                {"type": "file_search"}
            ],
            "metadata": {
                "team": "support"
            },
            "temperature": 0.2
        })
    );
}

#[test]
fn assistants_modify_posts_json_with_beta_header_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_assistant_modify")],
        json!(assistant_json("asst_abc123")),
    );
    let client = client_with(mock.clone());

    let assistant: Assistant = block_on(
        client.assistants().modify(
            "asst_abc123",
            ModifyAssistantRequest::builder()
                .model("gpt-4o")
                .name("HR Helper")
                .instructions("Always answer from the attached files.")
                .tool(json!({"type": "file_search"}))
                .extra("reasoning_effort", json!("medium"))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(assistant.id, "asst_abc123");
    assert_eq!(
        assistant.request_id().unwrap().as_str(),
        "req_assistant_modify"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/assistants/asst_abc123");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(request.header("openai-beta"), Some("assistants=v2"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-4o",
            "name": "HR Helper",
            "instructions": "Always answer from the attached files.",
            "tools": [
                {"type": "file_search"}
            ],
            "reasoning_effort": "medium"
        })
    );

    let empty_id = block_on(
        client
            .assistants()
            .modify("", ModifyAssistantRequest::builder().build().unwrap()),
    )
    .unwrap_err();
    assert!(matches!(empty_id.kind(), ErrorKind::InvalidConfig { .. }));

    let null_tool = ModifyAssistantRequest::builder()
        .tool(serde_json::Value::Null)
        .build()
        .unwrap_err();
    assert!(matches!(null_tool.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn assistants_list_with_query_parameters_uses_documented_filters() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_assistant_list_filtered")],
        json!({
            "object": "list",
            "data": [
                assistant_json("asst_filtered")
            ],
            "first_id": "asst_filtered",
            "last_id": "asst_filtered",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: AssistantPage = block_on(
        client.assistants().list_with(
            AssistantListRequest::builder()
                .limit(20)
                .order(AssistantListOrder::Asc)
                .after("asst after")
                .before("asst before")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(page.data[0].id, "asst_filtered");
    assert_eq!(
        page.request_id().unwrap().as_str(),
        "req_assistant_list_filtered"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(
        request.path(),
        "/v1/assistants?limit=20&order=asc&after=asst%20after&before=asst%20before"
    );
    assert_eq!(request.header("openai-beta"), Some("assistants=v2"));
    assert!(request.body().is_none());

    let zero_limit = AssistantListRequest::builder()
        .limit(0)
        .build()
        .unwrap_err();
    assert!(matches!(zero_limit.kind(), ErrorKind::InvalidConfig { .. }));
    let too_large_limit = AssistantListRequest::builder()
        .limit(101)
        .build()
        .unwrap_err();
    assert!(matches!(
        too_large_limit.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_after = AssistantListRequest::builder()
        .after(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_after.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_before = AssistantListRequest::builder()
        .before(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_before.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn assistants_list_retrieve_and_delete_use_beta_header_and_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_assistant_delete")],
        json!({
            "id": "asst_abc123",
            "object": "assistant.deleted",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_assistant_retrieve")],
        json!(assistant_json("asst_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_assistant_list")],
        json!({
            "object": "list",
            "data": [
                assistant_json("asst_abc123")
            ],
            "first_id": "asst_abc123",
            "last_id": "asst_abc123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: AssistantPage = block_on(client.assistants().list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "asst_abc123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_assistant_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/assistants");
    assert_eq!(list_request.header("openai-beta"), Some("assistants=v2"));

    let assistant: Assistant = block_on(client.assistants().retrieve("asst_abc123")).unwrap();
    assert_eq!(assistant.id, "asst_abc123");
    assert_eq!(
        assistant.request_id().unwrap().as_str(),
        "req_assistant_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(retrieve_request.path(), "/v1/assistants/asst_abc123");
    assert_eq!(
        retrieve_request.header("openai-beta"),
        Some("assistants=v2")
    );

    let deletion: AssistantDeletion = block_on(client.assistants().delete("asst_abc123")).unwrap();
    assert_eq!(deletion.id, "asst_abc123");
    assert!(deletion.deleted);
    assert_eq!(
        deletion.request_id().unwrap().as_str(),
        "req_assistant_delete"
    );
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(delete_request.path(), "/v1/assistants/asst_abc123");
    assert_eq!(delete_request.header("openai-beta"), Some("assistants=v2"));
}

#[test]
fn assistant_builders_and_path_methods_reject_missing_required_values() {
    let missing_model = CreateAssistantRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_model.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_tool = CreateAssistantRequest::builder()
        .model("gpt-4.1")
        .tool(json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(empty_tool.kind(), ErrorKind::InvalidConfig { .. }));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let retrieve_error = block_on(client.assistants().retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

fn assistant_json(assistant_id: &str) -> serde_json::Value {
    json!({
        "id": assistant_id,
        "object": "assistant",
        "created_at": 1711471533,
        "name": "Support assistant",
        "description": "Answers support questions",
        "model": "gpt-4.1",
        "instructions": "Use the support knowledge base.",
        "tools": [
            {"type": "file_search"}
        ],
        "metadata": {
            "team": "support"
        },
        "top_p": 1.0,
        "temperature": 0.2,
        "response_format": "auto"
    })
}

#[test]
fn threads_create_posts_json_with_beta_header_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_thread_create")],
        json!(thread_json("thread_abc123")),
    );
    let client = client_with(mock.clone());

    let thread: Thread = block_on(
        client.threads().create(
            CreateThreadRequest::builder()
                .message(json!({
                    "role": "user",
                    "content": "Use this file."
                }))
                .metadata("case", "123")
                .tool_resources(json!({
                    "file_search": {
                        "vector_store_ids": ["vs_abc123"]
                    }
                }))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(thread.id, "thread_abc123");
    assert_eq!(thread.object, "thread");
    assert_eq!(thread.metadata["case"], "123");
    assert_eq!(thread.request_id().unwrap().as_str(), "req_thread_create");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/threads");
    assert_eq!(request.header("openai-beta"), Some("assistants=v2"));
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "messages": [
                {
                    "role": "user",
                    "content": "Use this file."
                }
            ],
            "tool_resources": {
                "file_search": {
                    "vector_store_ids": ["vs_abc123"]
                }
            },
            "metadata": {
                "case": "123"
            }
        })
    );
}

#[test]
fn threads_retrieve_modify_and_delete_use_beta_header_and_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_thread_delete")],
        json!({
            "id": "thread_abc123",
            "object": "thread.deleted",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_thread_modify")],
        json!(thread_json("thread_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_thread_retrieve")],
        json!(thread_json("thread_abc123")),
    );
    let client = client_with(mock.clone());

    let thread: Thread = block_on(client.threads().retrieve("thread_abc123")).unwrap();
    assert_eq!(thread.id, "thread_abc123");
    assert_eq!(thread.request_id().unwrap().as_str(), "req_thread_retrieve");
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(retrieve_request.path(), "/v1/threads/thread_abc123");
    assert_eq!(
        retrieve_request.header("openai-beta"),
        Some("assistants=v2")
    );

    let modified: Thread = block_on(
        client.threads().modify(
            "thread_abc123",
            ModifyThreadRequest::builder()
                .metadata("case", "456")
                .tool_resources(json!({
                    "file_search": {
                        "vector_store_ids": ["vs_updated"]
                    }
                }))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(modified.id, "thread_abc123");
    assert_eq!(modified.request_id().unwrap().as_str(), "req_thread_modify");
    let modify_request = mock.first_request();
    assert_eq!(modify_request.method(), HttpMethod::Post);
    assert_eq!(modify_request.path(), "/v1/threads/thread_abc123");
    assert_eq!(modify_request.header("openai-beta"), Some("assistants=v2"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(modify_request.body().unwrap()).unwrap(),
        json!({
            "tool_resources": {
                "file_search": {
                    "vector_store_ids": ["vs_updated"]
                }
            },
            "metadata": {
                "case": "456"
            }
        })
    );

    let deletion: ThreadDeletion = block_on(client.threads().delete("thread_abc123")).unwrap();
    assert_eq!(deletion.id, "thread_abc123");
    assert!(deletion.deleted);
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_thread_delete");
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(delete_request.path(), "/v1/threads/thread_abc123");
    assert_eq!(delete_request.header("openai-beta"), Some("assistants=v2"));
}

#[test]
fn thread_builders_and_path_methods_reject_missing_required_values() {
    let invalid_message = CreateThreadRequest::builder()
        .message(json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_message.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let invalid_modify = ModifyThreadRequest::builder()
        .metadata("", "value")
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_modify.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let retrieve_error = block_on(client.threads().retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

fn thread_json(thread_id: &str) -> serde_json::Value {
    json!({
        "id": thread_id,
        "object": "thread",
        "created_at": 1711471533,
        "metadata": {
            "case": "123"
        },
        "tool_resources": {
            "file_search": {
                "vector_store_ids": ["vs_abc123"]
            }
        }
    })
}

#[test]
fn thread_messages_create_posts_json_with_beta_header_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_msg_create")],
        json!(thread_message_json("msg_abc123")),
    );
    let client = client_with(mock.clone());

    let message: ThreadMessage = block_on(
        client.threads().messages("thread_abc123").create(
            CreateThreadMessageRequest::builder()
                .role("user")
                .content("Please summarize this file.")
                .attachment(json!({
                    "file_id": "file-abc123",
                    "tools": [{"type": "file_search"}]
                }))
                .metadata("case", "123")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(message.id, "msg_abc123");
    assert_eq!(message.object, "thread.message");
    assert_eq!(message.thread_id, "thread_abc123");
    assert_eq!(message.role, "user");
    assert_eq!(message.request_id().unwrap().as_str(), "req_msg_create");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/threads/thread_abc123/messages");
    assert_eq!(request.header("openai-beta"), Some("assistants=v2"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "role": "user",
            "content": "Please summarize this file.",
            "attachments": [
                {
                    "file_id": "file-abc123",
                    "tools": [{"type": "file_search"}]
                }
            ],
            "metadata": {
                "case": "123"
            }
        })
    );
}

#[test]
fn thread_messages_list_retrieve_modify_and_delete_use_beta_header_and_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_msg_delete")],
        json!({
            "id": "msg_abc123",
            "object": "thread.message.deleted",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_msg_modify")],
        json!(thread_message_json("msg_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_msg_retrieve")],
        json!(thread_message_json("msg_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_msg_list")],
        json!({
            "object": "list",
            "data": [
                thread_message_json("msg_abc123")
            ],
            "first_id": "msg_abc123",
            "last_id": "msg_abc123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: ThreadMessagePage =
        block_on(client.threads().messages("thread_abc123").list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "msg_abc123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_msg_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/threads/thread_abc123/messages");
    assert_eq!(list_request.header("openai-beta"), Some("assistants=v2"));

    let retrieved: ThreadMessage = block_on(
        client
            .threads()
            .messages("thread_abc123")
            .retrieve("msg_abc123"),
    )
    .unwrap();
    assert_eq!(retrieved.id, "msg_abc123");
    assert_eq!(retrieved.request_id().unwrap().as_str(), "req_msg_retrieve");
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(
        retrieve_request.path(),
        "/v1/threads/thread_abc123/messages/msg_abc123"
    );
    assert_eq!(
        retrieve_request.header("openai-beta"),
        Some("assistants=v2")
    );

    let modified: ThreadMessage = block_on(
        client.threads().messages("thread_abc123").modify(
            "msg_abc123",
            ModifyThreadMessageRequest::builder()
                .metadata("case", "456")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(modified.id, "msg_abc123");
    assert_eq!(modified.request_id().unwrap().as_str(), "req_msg_modify");
    let modify_request = mock.first_request();
    assert_eq!(modify_request.method(), HttpMethod::Post);
    assert_eq!(
        modify_request.path(),
        "/v1/threads/thread_abc123/messages/msg_abc123"
    );
    assert_eq!(modify_request.header("openai-beta"), Some("assistants=v2"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(modify_request.body().unwrap()).unwrap(),
        json!({
            "metadata": {
                "case": "456"
            }
        })
    );

    let deletion: ThreadMessageDeletion = block_on(
        client
            .threads()
            .messages("thread_abc123")
            .delete("msg_abc123"),
    )
    .unwrap();
    assert_eq!(deletion.id, "msg_abc123");
    assert!(deletion.deleted);
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_msg_delete");
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(
        delete_request.path(),
        "/v1/threads/thread_abc123/messages/msg_abc123"
    );
    assert_eq!(delete_request.header("openai-beta"), Some("assistants=v2"));
}

#[test]
fn thread_messages_list_with_query_parameters_uses_documented_filters() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_msg_list_filtered")],
        json!({
            "object": "list",
            "data": [
                thread_message_json("msg_filtered")
            ],
            "first_id": "msg_filtered",
            "last_id": "msg_filtered",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: ThreadMessagePage = block_on(
        client.threads().messages("thread_abc123").list_with(
            ThreadMessageListRequest::builder()
                .limit(20)
                .order(ThreadMessageListOrder::Desc)
                .after("msg after")
                .before("msg before")
                .run_id("run filtered")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(page.data[0].id, "msg_filtered");
    assert_eq!(page.request_id().unwrap().as_str(), "req_msg_list_filtered");
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(
        request.path(),
        "/v1/threads/thread_abc123/messages?limit=20&order=desc&after=msg%20after&before=msg%20before&run_id=run%20filtered"
    );
    assert_eq!(request.header("openai-beta"), Some("assistants=v2"));
    assert!(request.body().is_none());

    let zero_limit = ThreadMessageListRequest::builder()
        .limit(0)
        .build()
        .unwrap_err();
    assert!(matches!(zero_limit.kind(), ErrorKind::InvalidConfig { .. }));
    let too_large_limit = ThreadMessageListRequest::builder()
        .limit(101)
        .build()
        .unwrap_err();
    assert!(matches!(
        too_large_limit.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_after = ThreadMessageListRequest::builder()
        .after(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_after.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_before = ThreadMessageListRequest::builder()
        .before(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_before.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_run_id = ThreadMessageListRequest::builder()
        .run_id(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_run_id.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn thread_message_builders_and_path_methods_reject_missing_required_values() {
    let missing_role = CreateThreadMessageRequest::builder()
        .content("hello")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_role.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_attachment = CreateThreadMessageRequest::builder()
        .role("user")
        .content("hello")
        .attachment(json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(
        null_attachment.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let invalid_modify = ModifyThreadMessageRequest::builder()
        .metadata("", "value")
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_modify.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let list_error = block_on(client.threads().messages("").list()).unwrap_err();
    assert!(matches!(list_error.kind(), ErrorKind::InvalidConfig { .. }));
}

fn thread_message_json(message_id: &str) -> serde_json::Value {
    json!({
        "id": message_id,
        "object": "thread.message",
        "created_at": 1711471534,
        "thread_id": "thread_abc123",
        "status": "completed",
        "incomplete_details": null,
        "completed_at": 1711471535,
        "incomplete_at": null,
        "role": "user",
        "content": [
            {
                "type": "text",
                "text": {
                    "value": "Please summarize this file.",
                    "annotations": []
                }
            }
        ],
        "assistant_id": null,
        "run_id": null,
        "attachments": [],
        "metadata": {
            "case": "123"
        }
    })
}

#[test]
fn threads_create_and_run_posts_json_with_beta_header_and_parses_run_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_thread_and_run")],
        json!(thread_run_json("run_abc123")),
    );
    let client = client_with(mock.clone());

    let run: ThreadRun = block_on(
        client.threads().create_and_run(
            CreateThreadAndRunRequest::builder()
                .assistant_id("asst_abc123")
                .thread(json!({
                    "messages": [
                        {
                            "role": "user",
                            "content": "Please summarize this file."
                        }
                    ],
                    "metadata": {
                        "case": "123"
                    }
                }))
                .instructions("Answer with short citations.")
                .metadata("case", "123")
                .extra("parallel_tool_calls", json!(true))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(run.id, "run_abc123");
    assert_eq!(run.thread_id, "thread_abc123");
    assert_eq!(run.assistant_id, "asst_abc123");
    assert_eq!(run.request_id().unwrap().as_str(), "req_thread_and_run");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/threads/runs");
    assert_eq!(request.header("openai-beta"), Some("assistants=v2"));
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "assistant_id": "asst_abc123",
            "thread": {
                "messages": [
                    {
                        "role": "user",
                        "content": "Please summarize this file."
                    }
                ],
                "metadata": {
                    "case": "123"
                }
            },
            "instructions": "Answer with short citations.",
            "metadata": {
                "case": "123"
            },
            "parallel_tool_calls": true
        })
    );
}

#[test]
fn thread_runs_create_posts_json_with_beta_header_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_run_create")],
        json!(thread_run_json("run_abc123")),
    );
    let client = client_with(mock.clone());

    let run: ThreadRun = block_on(
        client.threads().runs("thread_abc123").create(
            CreateThreadRunRequest::builder()
                .assistant_id("asst_abc123")
                .instructions("Answer with short citations.")
                .tool(json!({"type": "file_search"}))
                .metadata("case", "123")
                .extra("parallel_tool_calls", json!(true))
                .include_file_search_result_content()
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(run.id, "run_abc123");
    assert_eq!(run.object, "thread.run");
    assert_eq!(run.thread_id, "thread_abc123");
    assert_eq!(run.assistant_id, "asst_abc123");
    assert_eq!(run.status, "queued");
    assert_eq!(run.request_id().unwrap().as_str(), "req_run_create");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(
        request.path(),
        "/v1/threads/thread_abc123/runs?include[]=step_details.tool_calls%5B*%5D.file_search.results%5B*%5D.content"
    );
    assert_eq!(request.header("openai-beta"), Some("assistants=v2"));
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "assistant_id": "asst_abc123",
            "instructions": "Answer with short citations.",
            "tools": [
                {"type": "file_search"}
            ],
            "metadata": {
                "case": "123"
            },
            "parallel_tool_calls": true
        })
    );
}

#[test]
fn thread_runs_list_retrieve_modify_cancel_and_submit_tool_outputs_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_submit_outputs")],
        json!(thread_run_json("run_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_run_cancel")],
        json!(thread_run_json("run_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_run_modify")],
        json!(thread_run_json("run_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_run_retrieve")],
        json!(thread_run_json("run_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_run_list")],
        json!({
            "object": "list",
            "data": [
                thread_run_json("run_abc123")
            ],
            "first_id": "run_abc123",
            "last_id": "run_abc123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: ThreadRunPage = block_on(client.threads().runs("thread_abc123").list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "run_abc123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_run_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/threads/thread_abc123/runs");
    assert_eq!(list_request.header("openai-beta"), Some("assistants=v2"));

    let retrieved: ThreadRun = block_on(
        client
            .threads()
            .runs("thread_abc123")
            .retrieve("run_abc123"),
    )
    .unwrap();
    assert_eq!(retrieved.id, "run_abc123");
    assert_eq!(retrieved.request_id().unwrap().as_str(), "req_run_retrieve");
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(
        retrieve_request.path(),
        "/v1/threads/thread_abc123/runs/run_abc123"
    );
    assert_eq!(
        retrieve_request.header("openai-beta"),
        Some("assistants=v2")
    );

    let modified: ThreadRun = block_on(
        client.threads().runs("thread_abc123").modify(
            "run_abc123",
            ModifyThreadRunRequest::builder()
                .metadata("case", "456")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(modified.id, "run_abc123");
    assert_eq!(modified.request_id().unwrap().as_str(), "req_run_modify");
    let modify_request = mock.first_request();
    assert_eq!(modify_request.method(), HttpMethod::Post);
    assert_eq!(
        modify_request.path(),
        "/v1/threads/thread_abc123/runs/run_abc123"
    );
    assert_eq!(modify_request.header("openai-beta"), Some("assistants=v2"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(modify_request.body().unwrap()).unwrap(),
        json!({
            "metadata": {
                "case": "456"
            }
        })
    );

    let cancelled: ThreadRun =
        block_on(client.threads().runs("thread_abc123").cancel("run_abc123")).unwrap();
    assert_eq!(cancelled.id, "run_abc123");
    assert_eq!(cancelled.request_id().unwrap().as_str(), "req_run_cancel");
    let cancel_request = mock.first_request();
    assert_eq!(cancel_request.method(), HttpMethod::Post);
    assert_eq!(
        cancel_request.path(),
        "/v1/threads/thread_abc123/runs/run_abc123/cancel"
    );
    assert_eq!(cancel_request.header("openai-beta"), Some("assistants=v2"));

    let submitted: ThreadRun = block_on(
        client.threads().runs("thread_abc123").submit_tool_outputs(
            "run_abc123",
            SubmitToolOutputsRequest::builder()
                .tool_output("call_abc123", "done")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(submitted.id, "run_abc123");
    assert_eq!(
        submitted.request_id().unwrap().as_str(),
        "req_submit_outputs"
    );
    let submit_request = mock.first_request();
    assert_eq!(submit_request.method(), HttpMethod::Post);
    assert_eq!(
        submit_request.path(),
        "/v1/threads/thread_abc123/runs/run_abc123/submit_tool_outputs"
    );
    assert_eq!(submit_request.header("openai-beta"), Some("assistants=v2"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(submit_request.body().unwrap()).unwrap(),
        json!({
            "tool_outputs": [
                {
                    "tool_call_id": "call_abc123",
                    "output": "done"
                }
            ]
        })
    );
}

#[test]
fn thread_runs_list_with_query_parameters_uses_documented_filters() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_run_list_filtered")],
        json!({
            "object": "list",
            "data": [
                thread_run_json("run_filtered")
            ],
            "first_id": "run_filtered",
            "last_id": "run_filtered",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: ThreadRunPage = block_on(
        client.threads().runs("thread_abc123").list_with(
            ThreadRunListRequest::builder()
                .limit(20)
                .order(ThreadRunListOrder::Asc)
                .after("run after")
                .before("run before")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(page.data[0].id, "run_filtered");
    assert_eq!(page.request_id().unwrap().as_str(), "req_run_list_filtered");
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(
        request.path(),
        "/v1/threads/thread_abc123/runs?limit=20&order=asc&after=run%20after&before=run%20before"
    );
    assert_eq!(request.header("openai-beta"), Some("assistants=v2"));
    assert!(request.body().is_none());

    let zero_limit = ThreadRunListRequest::builder()
        .limit(0)
        .build()
        .unwrap_err();
    assert!(matches!(zero_limit.kind(), ErrorKind::InvalidConfig { .. }));
    let too_large_limit = ThreadRunListRequest::builder()
        .limit(101)
        .build()
        .unwrap_err();
    assert!(matches!(
        too_large_limit.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_after = ThreadRunListRequest::builder()
        .after(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_after.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_before = ThreadRunListRequest::builder()
        .before(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_before.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn run_steps_list_and_retrieve_use_beta_header_and_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_step_retrieve")],
        json!(run_step_json("step_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_step_list")],
        json!({
            "object": "list",
            "data": [
                run_step_json("step_abc123")
            ],
            "first_id": "step_abc123",
            "last_id": "step_abc123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: RunStepPage = block_on(
        client
            .threads()
            .runs("thread_abc123")
            .steps("run_abc123")
            .list(),
    )
    .unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "step_abc123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_step_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(
        list_request.path(),
        "/v1/threads/thread_abc123/runs/run_abc123/steps"
    );
    assert_eq!(list_request.header("openai-beta"), Some("assistants=v2"));

    let step: RunStep = block_on(
        client
            .threads()
            .runs("thread_abc123")
            .steps("run_abc123")
            .retrieve("step_abc123"),
    )
    .unwrap();
    assert_eq!(step.id, "step_abc123");
    assert_eq!(step.run_id, "run_abc123");
    assert_eq!(step.request_id().unwrap().as_str(), "req_step_retrieve");
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(
        retrieve_request.path(),
        "/v1/threads/thread_abc123/runs/run_abc123/steps/step_abc123"
    );
    assert_eq!(
        retrieve_request.header("openai-beta"),
        Some("assistants=v2")
    );
}

#[test]
fn run_steps_list_with_query_parameters_uses_documented_filters() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_step_list_filtered")],
        json!({
            "object": "list",
            "data": [
                run_step_json("step_filtered")
            ],
            "first_id": "step_filtered",
            "last_id": "step_filtered",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: RunStepPage = block_on(
        client
            .threads()
            .runs("thread_abc123")
            .steps("run_abc123")
            .list_with(
                RunStepListRequest::builder()
                    .limit(20)
                    .order(RunStepListOrder::Desc)
                    .after("step after")
                    .before("step before")
                    .include_file_search_result_content()
                    .build()
                    .unwrap(),
            ),
    )
    .unwrap();

    assert_eq!(page.data[0].id, "step_filtered");
    assert_eq!(
        page.request_id().unwrap().as_str(),
        "req_step_list_filtered"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(
        request.path(),
        "/v1/threads/thread_abc123/runs/run_abc123/steps?limit=20&order=desc&after=step%20after&before=step%20before&include[]=step_details.tool_calls%5B*%5D.file_search.results%5B*%5D.content"
    );
    assert_eq!(request.header("openai-beta"), Some("assistants=v2"));
    assert!(request.body().is_none());

    let zero_limit = RunStepListRequest::builder().limit(0).build().unwrap_err();
    assert!(matches!(zero_limit.kind(), ErrorKind::InvalidConfig { .. }));
    let too_large_limit = RunStepListRequest::builder()
        .limit(101)
        .build()
        .unwrap_err();
    assert!(matches!(
        too_large_limit.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_after = RunStepListRequest::builder()
        .after(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_after.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_before = RunStepListRequest::builder()
        .before(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_before.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn run_steps_retrieve_with_query_parameters_includes_file_search_result_content() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_step_retrieve_filtered")],
        json!(run_step_json("step_filtered")),
    );
    let client = client_with(mock.clone());

    let step: RunStep = block_on(
        client
            .threads()
            .runs("thread_abc123")
            .steps("run_abc123")
            .retrieve_with(
                "step_filtered",
                RunStepRetrieveRequest::builder()
                    .include_file_search_result_content()
                    .build(),
            ),
    )
    .unwrap();

    assert_eq!(step.id, "step_filtered");
    assert_eq!(
        step.request_id().unwrap().as_str(),
        "req_step_retrieve_filtered"
    );
    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(
        request.path(),
        "/v1/threads/thread_abc123/runs/run_abc123/steps/step_filtered?include[]=step_details.tool_calls%5B*%5D.file_search.results%5B*%5D.content"
    );
    assert_eq!(request.header("openai-beta"), Some("assistants=v2"));
    assert!(request.body().is_none());
}

#[test]
fn run_builders_and_path_methods_reject_missing_required_values() {
    let missing_create_and_run_assistant =
        CreateThreadAndRunRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_create_and_run_assistant.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_thread = CreateThreadAndRunRequest::builder()
        .assistant_id("asst_abc123")
        .thread(json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(
        null_thread.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_assistant = CreateThreadRunRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_assistant.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_tool = CreateThreadRunRequest::builder()
        .assistant_id("asst_abc123")
        .tool(json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(null_tool.kind(), ErrorKind::InvalidConfig { .. }));

    let invalid_modify = ModifyThreadRunRequest::builder()
        .metadata("", "value")
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_modify.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_outputs = SubmitToolOutputsRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_outputs.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let list_error = block_on(client.threads().runs("").list()).unwrap_err();
    assert!(matches!(list_error.kind(), ErrorKind::InvalidConfig { .. }));

    let retrieve_error = block_on(client.threads().runs("thread_abc123").retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let step_error = block_on(client.threads().runs("thread_abc123").steps("").list()).unwrap_err();
    assert!(matches!(step_error.kind(), ErrorKind::InvalidConfig { .. }));
}

fn thread_run_json(run_id: &str) -> serde_json::Value {
    json!({
        "id": run_id,
        "object": "thread.run",
        "created_at": 1711471536,
        "thread_id": "thread_abc123",
        "assistant_id": "asst_abc123",
        "status": "queued",
        "required_action": null,
        "last_error": null,
        "expires_at": 1711472136,
        "started_at": null,
        "cancelled_at": null,
        "failed_at": null,
        "completed_at": null,
        "incomplete_details": null,
        "model": "gpt-4.1",
        "instructions": "Answer with short citations.",
        "tools": [
            {"type": "file_search"}
        ],
        "metadata": {
            "case": "123"
        },
        "usage": null,
        "temperature": 1.0,
        "top_p": 1.0,
        "max_prompt_tokens": null,
        "max_completion_tokens": null,
        "truncation_strategy": {
            "type": "auto",
            "last_messages": null
        },
        "response_format": "auto",
        "tool_choice": "auto",
        "parallel_tool_calls": true
    })
}

fn run_step_json(step_id: &str) -> serde_json::Value {
    json!({
        "id": step_id,
        "object": "thread.run.step",
        "created_at": 1711471537,
        "assistant_id": "asst_abc123",
        "thread_id": "thread_abc123",
        "run_id": "run_abc123",
        "type": "message_creation",
        "status": "completed",
        "step_details": {
            "type": "message_creation",
            "message_creation": {
                "message_id": "msg_abc123"
            }
        },
        "last_error": null,
        "expired_at": null,
        "cancelled_at": null,
        "failed_at": null,
        "completed_at": 1711471538,
        "metadata": {
            "case": "123"
        },
        "usage": {
            "prompt_tokens": 10,
            "completion_tokens": 2,
            "total_tokens": 12
        }
    })
}

#[test]
fn chat_completions_create_posts_json_to_v1_chat_completions_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_chat")],
        json!({
            "id": "chatcmpl_123",
            "object": "chat.completion",
            "created": 1700000000,
            "model": "gpt-5.1",
            "choices": [
                {
                    "index": 0,
                    "message": {
                        "role": "assistant",
                        "content": "hello"
                    },
                    "finish_reason": "stop"
                }
            ],
            "usage": {
                "prompt_tokens": 5,
                "completion_tokens": 2,
                "total_tokens": 7
            }
        }),
    );
    let client = client_with(mock.clone());

    let response: ChatCompletion = block_on(
        client.chat().completions().create(
            CreateChatCompletionRequest::builder()
                .model("gpt-5.1")
                .message(ChatMessage::developer("You are concise."))
                .message(ChatMessage::user("Say hello"))
                .max_completion_tokens(16)
                .temperature(0.2)
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(response.id, "chatcmpl_123");
    assert_eq!(response.object, "chat.completion");
    assert_eq!(response.created, 1700000000);
    assert_eq!(response.model, "gpt-5.1");
    assert_eq!(response.request_id().unwrap().as_str(), "req_chat");
    assert_eq!(response.choices[0].index, 0);
    assert_eq!(response.choices[0].message.role, "assistant");
    assert_eq!(
        response.choices[0].message.content.as_deref(),
        Some("hello")
    );
    assert_eq!(response.choices[0].finish_reason.as_deref(), Some("stop"));
    let usage = response.usage.unwrap();
    assert_eq!(usage.prompt_tokens, 5);
    assert_eq!(usage.completion_tokens, 2);
    assert_eq!(usage.total_tokens, 7);

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/chat/completions");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-5.1",
            "messages": [
                {"role": "developer", "content": "You are concise."},
                {"role": "user", "content": "Say hello"}
            ],
            "max_completion_tokens": 16,
            "temperature": 0.2
        })
    );
}

#[test]
fn completions_create_posts_json_to_v1_completions_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_completion")],
        json!({
            "id": "cmpl_123",
            "object": "text_completion",
            "created": 1700000000,
            "model": "gpt-3.5-turbo-instruct",
            "choices": [
                {
                    "text": " completion",
                    "index": 0,
                    "logprobs": null,
                    "finish_reason": "stop"
                }
            ],
            "usage": {
                "prompt_tokens": 3,
                "completion_tokens": 2,
                "total_tokens": 5
            },
            "system_fingerprint": "fp_123"
        }),
    );
    let client = client_with(mock.clone());

    let completion: Completion = block_on(
        client.completions().create(
            CreateCompletionRequest::builder()
                .model("gpt-3.5-turbo-instruct")
                .prompt("This is a test.")
                .max_tokens(8)
                .temperature(0.2)
                .extra("seed", json!(1234))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(completion.id, "cmpl_123");
    assert_eq!(completion.request_id().unwrap().as_str(), "req_completion");
    assert_eq!(completion.choices[0].text, " completion");
    assert_eq!(completion.usage.as_ref().unwrap().total_tokens, 5);
    assert_eq!(completion.system_fingerprint.as_deref(), Some("fp_123"));

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/completions");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-3.5-turbo-instruct",
            "prompt": "This is a test.",
            "max_tokens": 8,
            "temperature": 0.2,
            "seed": 1234
        })
    );
}

#[test]
fn completion_stream_decodes_data_only_sse_and_stops_at_done() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("content-type", "text/event-stream")],
        concat!(
            "data: {\"id\":\"cmpl_123\",\"object\":\"text_completion\",\"created\":1700000000,\"model\":\"gpt-3.5-turbo-instruct\",\"choices\":[{\"text\":\"hel\",\"index\":0,\"logprobs\":null,\"finish_reason\":null}]}\n\n",
            ": keepalive\n\n",
            "data: {\"id\":\"cmpl_123\",\"object\":\"text_completion\",\"created\":1700000000,\"model\":\"gpt-3.5-turbo-instruct\",\"choices\":[{\"text\":\"lo\",\"index\":0,\"logprobs\":null,\"finish_reason\":\"stop\"}]}\n\n",
            "data: [DONE]\n\n"
        ),
    );
    let client = client_with(mock.clone());

    let mut stream = block_on(
        client.completions().create_stream(
            CreateCompletionRequest::builder()
                .model("gpt-3.5-turbo-instruct")
                .prompt(CompletionPrompt::tokens([1, 2, 3]))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    let first = block_on(stream.next()).unwrap().unwrap();
    let second = block_on(stream.next()).unwrap().unwrap();
    assert_eq!(first.event, CompletionStreamEvent::Completion);
    assert_eq!(first.completion.choices[0].text, "hel");
    assert_eq!(
        second.completion.choices[0].finish_reason.as_deref(),
        Some("stop")
    );
    assert!(block_on(stream.next()).is_none());

    let request = mock.first_request();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-3.5-turbo-instruct",
            "prompt": [1, 2, 3],
            "stream": true
        })
    );
}

#[test]
fn completion_request_builder_rejects_missing_required_fields() {
    let missing_prompt = CreateCompletionRequest::builder()
        .model("gpt-3.5-turbo-instruct")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_prompt.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_model = CreateCompletionRequest::builder()
        .model(" ")
        .prompt("test")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_model.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_prompt = CreateCompletionRequest::builder()
        .model("gpt-3.5-turbo-instruct")
        .prompt(CompletionPrompt::Null)
        .build()
        .unwrap();
    assert!(matches!(null_prompt.prompt, CompletionPrompt::Null));

    let logprobs_above_documented_maximum = CreateCompletionRequest::builder()
        .model("gpt-3.5-turbo-instruct")
        .prompt("test")
        .logprobs(6)
        .build()
        .unwrap_err();
    assert!(matches!(
        logprobs_above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let frequency_penalty_below_documented_minimum = CreateCompletionRequest::builder()
        .model("gpt-3.5-turbo-instruct")
        .prompt("test")
        .frequency_penalty(-2.1)
        .build()
        .unwrap_err();
    assert!(matches!(
        frequency_penalty_below_documented_minimum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let presence_penalty_above_documented_maximum = CreateCompletionRequest::builder()
        .model("gpt-3.5-turbo-instruct")
        .prompt("test")
        .presence_penalty(2.1)
        .build()
        .unwrap_err();
    assert!(matches!(
        presence_penalty_above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let temperature_above_documented_maximum = CreateCompletionRequest::builder()
        .model("gpt-3.5-turbo-instruct")
        .prompt("test")
        .temperature(2.1)
        .build()
        .unwrap_err();
    assert!(matches!(
        temperature_above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let top_p_above_documented_maximum = CreateCompletionRequest::builder()
        .model("gpt-3.5-turbo-instruct")
        .prompt("test")
        .top_p(1.1)
        .build()
        .unwrap_err();
    assert!(matches!(
        top_p_above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let n_below_documented_minimum = CreateCompletionRequest::builder()
        .model("gpt-3.5-turbo-instruct")
        .prompt("test")
        .n(0)
        .build()
        .unwrap_err();
    assert!(matches!(
        n_below_documented_minimum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let n_above_documented_maximum = CreateCompletionRequest::builder()
        .model("gpt-3.5-turbo-instruct")
        .prompt("test")
        .n(129)
        .build()
        .unwrap_err();
    assert!(matches!(
        n_above_documented_maximum.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn chat_completion_request_builder_rejects_missing_required_fields() {
    let missing_messages = CreateChatCompletionRequest::builder()
        .model("gpt-5.1")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_messages.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_model = CreateChatCompletionRequest::builder()
        .model("")
        .message(ChatMessage::user("hello"))
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_model.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn chat_completions_list_retrieve_modify_and_delete_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_chat_delete")],
        json!({
            "id": "chatcmpl_123",
            "object": "chat.completion.deleted",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_chat_modify")],
        json!({
            "id": "chatcmpl_123",
            "object": "chat.completion",
            "created": 1700000000,
            "model": "gpt-5.1",
            "choices": [],
            "metadata": {
                "case": "stored"
            }
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_chat_retrieve")],
        json!({
            "id": "chatcmpl_123",
            "object": "chat.completion",
            "created": 1700000000,
            "model": "gpt-5.1",
            "choices": []
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_chat_list")],
        json!({
            "object": "list",
            "data": [
                {
                    "id": "chatcmpl_123",
                    "object": "chat.completion",
                    "created": 1700000000,
                    "model": "gpt-5.1",
                    "choices": []
                }
            ],
            "first_id": "chatcmpl_123",
            "last_id": "chatcmpl_123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());
    let completions = client.chat().completions();

    let page: ChatCompletionPage = block_on(completions.list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "chatcmpl_123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_chat_list");

    let retrieved = block_on(completions.retrieve("chatcmpl_123")).unwrap();
    assert_eq!(retrieved.id, "chatcmpl_123");
    assert_eq!(
        retrieved.request_id().unwrap().as_str(),
        "req_chat_retrieve"
    );

    let modified = block_on(
        completions.modify(
            "chatcmpl_123",
            ModifyChatCompletionRequest::builder()
                .metadata("case", "stored")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(modified.extra["metadata"]["case"], "stored");
    assert_eq!(modified.request_id().unwrap().as_str(), "req_chat_modify");

    let deletion: ChatCompletionDeletion = block_on(completions.delete("chatcmpl_123")).unwrap();
    assert_eq!(deletion.id, "chatcmpl_123");
    assert_eq!(deletion.object, "chat.completion.deleted");
    assert!(deletion.deleted);
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_chat_delete");

    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/chat/completions");
    assert!(list_request.body().is_none());

    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(retrieve_request.path(), "/v1/chat/completions/chatcmpl_123");

    let modify_request = mock.first_request();
    assert_eq!(modify_request.method(), HttpMethod::Post);
    assert_eq!(modify_request.path(), "/v1/chat/completions/chatcmpl_123");
    assert_eq!(
        modify_request.header("content-type"),
        Some("application/json")
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(modify_request.body().unwrap()).unwrap(),
        json!({
            "metadata": {
                "case": "stored"
            }
        })
    );

    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(delete_request.path(), "/v1/chat/completions/chatcmpl_123");
    assert!(delete_request.body().is_none());
}

#[test]
fn chat_completion_messages_list_gets_stored_messages() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_chat_messages")],
        json!({
            "object": "list",
            "data": [
                {
                    "id": "chatcmpl-msg_123",
                    "object": "chat.completion.message",
                    "role": "assistant",
                    "content": "hello"
                }
            ],
            "first_id": "chatcmpl-msg_123",
            "last_id": "chatcmpl-msg_123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: ChatCompletionMessagePage =
        block_on(client.chat().completions().messages().list("chatcmpl_123")).unwrap();

    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "chatcmpl-msg_123");
    assert_eq!(page.data[0].role, "assistant");
    assert_eq!(page.data[0].content.as_deref(), Some("hello"));
    assert_eq!(page.request_id().unwrap().as_str(), "req_chat_messages");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/chat/completions/chatcmpl_123/messages");
    assert!(request.body().is_none());
}

#[test]
fn chat_completion_stored_methods_reject_missing_required_values() {
    let mock = MockTransport::default();
    let completions = client_with(mock).chat().completions();

    let retrieve_error = block_on(completions.retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let modify_error = ModifyChatCompletionRequest::builder()
        .metadata("", "stored")
        .build()
        .unwrap_err();
    assert!(matches!(
        modify_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let delete_error = block_on(completions.delete("")).unwrap_err();
    assert!(matches!(
        delete_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let messages_error = block_on(completions.messages().list("")).unwrap_err();
    assert!(matches!(
        messages_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn api_errors_preserve_status_request_id_and_openai_fields() {
    let mock = MockTransport::default();
    mock.push_json(
        429,
        &[("x-request-id", "req_rate_limited")],
        json!({
            "error": {
                "message": "Rate limit reached",
                "type": "rate_limit_error",
                "code": "rate_limit_exceeded",
                "param": "input"
            }
        }),
    );
    let client = client_with(mock);

    let error = block_on(
        client.responses().create(
            CreateResponseRequest::builder()
                .model("gpt-5.1")
                .input("Say hello")
                .build()
                .unwrap(),
        ),
    )
    .unwrap_err();

    match error.kind() {
        ErrorKind::Api(ApiError {
            status,
            request_id,
            error,
            ..
        }) => {
            assert_eq!(*status, 429);
            assert_eq!(request_id.as_ref().unwrap().as_str(), "req_rate_limited");
            assert_eq!(error.message, "Rate limit reached");
            assert_eq!(error.r#type.as_deref(), Some("rate_limit_error"));
            assert_eq!(error.code.as_deref(), Some("rate_limit_exceeded"));
            assert_eq!(error.param.as_deref(), Some("input"));
        }
        other => panic!("expected API error, got {other:?}"),
    }
    let debug = format!("{error:?}");
    assert!(!debug.contains("Bearer"));
}

#[test]
fn conversations_create_retrieve_modify_and_delete_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_conv_delete")],
        json!({
            "id": "conv_abc123",
            "object": "conversation.deleted",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_conv_modify")],
        json!(conversation_json("conv_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_conv_retrieve")],
        json!(conversation_json("conv_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_conv_create")],
        json!(conversation_json("conv_abc123")),
    );
    let client = client_with(mock.clone());

    let created: Conversation = block_on(
        client.conversations().create(
            CreateConversationRequest::builder()
                .metadata("case", "123")
                .extra(
                    "items",
                    json!([
                        {
                            "type": "message",
                            "role": "user",
                            "content": "Remember this context."
                        }
                    ]),
                )
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(created.id, "conv_abc123");
    assert_eq!(created.request_id().unwrap().as_str(), "req_conv_create");
    let create_request = mock.first_request();
    assert_eq!(create_request.method(), HttpMethod::Post);
    assert_eq!(create_request.path(), "/v1/conversations");
    assert_eq!(
        create_request.header("content-type"),
        Some("application/json")
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(create_request.body().unwrap()).unwrap(),
        json!({
            "metadata": {
                "case": "123"
            },
            "items": [
                {
                    "type": "message",
                    "role": "user",
                    "content": "Remember this context."
                }
            ]
        })
    );

    let retrieved: Conversation = block_on(client.conversations().retrieve("conv_abc123")).unwrap();
    assert_eq!(retrieved.id, "conv_abc123");
    assert_eq!(
        retrieved.request_id().unwrap().as_str(),
        "req_conv_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(retrieve_request.path(), "/v1/conversations/conv_abc123");
    assert!(retrieve_request.body().is_none());

    let modified: Conversation = block_on(
        client.conversations().modify(
            "conv_abc123",
            ModifyConversationRequest::builder()
                .metadata("case", "456")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(modified.id, "conv_abc123");
    assert_eq!(modified.request_id().unwrap().as_str(), "req_conv_modify");
    let modify_request = mock.first_request();
    assert_eq!(modify_request.method(), HttpMethod::Post);
    assert_eq!(modify_request.path(), "/v1/conversations/conv_abc123");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(modify_request.body().unwrap()).unwrap(),
        json!({
            "metadata": {
                "case": "456"
            }
        })
    );

    let deletion: ConversationDeletion =
        block_on(client.conversations().delete("conv_abc123")).unwrap();
    assert_eq!(deletion.id, "conv_abc123");
    assert!(deletion.deleted);
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_conv_delete");
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(delete_request.path(), "/v1/conversations/conv_abc123");
    assert!(delete_request.body().is_none());
}

#[test]
fn conversation_items_create_list_retrieve_and_delete_use_documented_paths() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_item_delete")],
        json!({
            "id": "ci_abc123",
            "object": "conversation.item.deleted",
            "deleted": true
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_item_retrieve")],
        json!(conversation_item_json("ci_abc123")),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_item_list")],
        json!({
            "object": "list",
            "data": [
                conversation_item_json("ci_abc123")
            ],
            "first_id": "ci_abc123",
            "last_id": "ci_abc123",
            "has_more": false
        }),
    );
    mock.push_json(
        200,
        &[("x-request-id", "req_item_create")],
        json!(conversation_item_json("ci_abc123")),
    );
    let client = client_with(mock.clone());

    let item: ConversationItem = block_on(
        client.conversations().items("conv_abc123").create(
            CreateConversationItemRequest::builder()
                .item(json!({
                    "type": "message",
                    "role": "user",
                    "content": [
                        {
                            "type": "input_text",
                            "text": "Hello"
                        }
                    ]
                }))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();
    assert_eq!(item.id, "ci_abc123");
    assert_eq!(item.request_id().unwrap().as_str(), "req_item_create");
    let create_request = mock.first_request();
    assert_eq!(create_request.method(), HttpMethod::Post);
    assert_eq!(create_request.path(), "/v1/conversations/conv_abc123/items");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(create_request.body().unwrap()).unwrap(),
        json!({
            "item": {
                "type": "message",
                "role": "user",
                "content": [
                    {
                        "type": "input_text",
                        "text": "Hello"
                    }
                ]
            }
        })
    );

    let page: ConversationItemPage =
        block_on(client.conversations().items("conv_abc123").list()).unwrap();
    assert_eq!(page.object, "list");
    assert_eq!(page.data[0].id, "ci_abc123");
    assert_eq!(page.request_id().unwrap().as_str(), "req_item_list");
    let list_request = mock.first_request();
    assert_eq!(list_request.method(), HttpMethod::Get);
    assert_eq!(list_request.path(), "/v1/conversations/conv_abc123/items");

    let retrieved: ConversationItem = block_on(
        client
            .conversations()
            .items("conv_abc123")
            .retrieve("ci_abc123"),
    )
    .unwrap();
    assert_eq!(retrieved.id, "ci_abc123");
    assert_eq!(
        retrieved.request_id().unwrap().as_str(),
        "req_item_retrieve"
    );
    let retrieve_request = mock.first_request();
    assert_eq!(retrieve_request.method(), HttpMethod::Get);
    assert_eq!(
        retrieve_request.path(),
        "/v1/conversations/conv_abc123/items/ci_abc123"
    );

    let deletion: ConversationItemDeletion = block_on(
        client
            .conversations()
            .items("conv_abc123")
            .delete("ci_abc123"),
    )
    .unwrap();
    assert_eq!(deletion.id, "ci_abc123");
    assert!(deletion.deleted);
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_item_delete");
    let delete_request = mock.first_request();
    assert_eq!(delete_request.method(), HttpMethod::Delete);
    assert_eq!(
        delete_request.path(),
        "/v1/conversations/conv_abc123/items/ci_abc123"
    );
}

#[test]
fn conversation_builders_and_path_methods_reject_missing_required_values() {
    let invalid_metadata = CreateConversationRequest::builder()
        .metadata("", "value")
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_metadata.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let invalid_modify = ModifyConversationRequest::builder()
        .metadata("", "value")
        .build()
        .unwrap_err();
    assert!(matches!(
        invalid_modify.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_item = CreateConversationItemRequest::builder()
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_item.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_item = CreateConversationItemRequest::builder()
        .item(json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(null_item.kind(), ErrorKind::InvalidConfig { .. }));

    let mock = MockTransport::default();
    let client = client_with(mock);
    let retrieve_error = block_on(client.conversations().retrieve("")).unwrap_err();
    assert!(matches!(
        retrieve_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let list_error = block_on(client.conversations().items("").list()).unwrap_err();
    assert!(matches!(list_error.kind(), ErrorKind::InvalidConfig { .. }));

    let item_error =
        block_on(client.conversations().items("conv_abc123").retrieve("")).unwrap_err();
    assert!(matches!(item_error.kind(), ErrorKind::InvalidConfig { .. }));
}

fn conversation_json(conversation_id: &str) -> serde_json::Value {
    json!({
        "id": conversation_id,
        "object": "conversation",
        "created_at": 1711471533,
        "metadata": {
            "case": "123"
        }
    })
}

fn conversation_item_json(item_id: &str) -> serde_json::Value {
    json!({
        "id": item_id,
        "object": "conversation.item",
        "created_at": 1711471534,
        "type": "message",
        "role": "user",
        "content": [
            {
                "type": "input_text",
                "text": "Hello"
            }
        ]
    })
}

#[test]
fn response_retrieve_gets_v1_responses_by_id() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_retrieve")],
        json!({
            "id": "resp_123",
            "object": "response",
            "model": "gpt-5.1",
            "output": []
        }),
    );
    let client = client_with(mock.clone());

    let response = block_on(client.responses().retrieve("resp_123")).unwrap();

    assert_eq!(response.id, "resp_123");
    assert_eq!(response.request_id().unwrap().as_str(), "req_retrieve");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/responses/resp_123");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    assert!(request.body().is_none());
}

#[test]
fn response_retrieve_rejects_empty_response_id() {
    let mock = MockTransport::default();
    let client = client_with(mock);

    let error = block_on(client.responses().retrieve("")).unwrap_err();

    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn realtime_client_secrets_create_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_realtime_secret")],
        json!({
            "value": "ek_test_secret",
            "expires_at": 1711475133,
            "session": {
                "type": "realtime",
                "model": "gpt-realtime",
                "modalities": ["audio", "text"],
                "instructions": "Speak briefly."
            }
        }),
    );
    let client = client_with(mock.clone());

    let secret: RealtimeClientSecret = block_on(
        client.realtime().client_secrets().create(
            CreateRealtimeClientSecretRequest::builder()
                .session(
                    RealtimeSessionConfig::builder("realtime")
                        .model("gpt-realtime")
                        .extra("modalities", json!(["audio", "text"]))
                        .extra("instructions", json!("Speak briefly."))
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(secret.value.as_str(), "ek_test_secret");
    assert_eq!(secret.expires_at, Some(1711475133));
    assert_eq!(secret.session["type"], "realtime");
    assert_eq!(secret.request_id().unwrap().as_str(), "req_realtime_secret");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/realtime/client_secrets");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "session": {
                "type": "realtime",
                "model": "gpt-realtime",
                "modalities": ["audio", "text"],
                "instructions": "Speak briefly."
            }
        })
    );
}

#[test]
fn realtime_sessions_create_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_realtime_session")],
        json!({
            "id": "sess_001",
            "object": "realtime.session",
            "model": "gpt-realtime",
            "modalities": ["audio", "text"],
            "instructions": "Speak briefly.",
            "client_secret": {
                "value": "ek_session_secret",
                "expires_at": 1711475133
            }
        }),
    );
    let client = client_with(mock.clone());

    let session: RealtimeSession = block_on(
        client.realtime().sessions().create(
            CreateRealtimeSessionRequest::builder()
                .model("gpt-realtime")
                .extra("modalities", json!(["audio", "text"]))
                .extra("instructions", json!("Speak briefly."))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(session.id, "sess_001");
    assert_eq!(session.object, "realtime.session");
    assert_eq!(session.model, "gpt-realtime");
    assert_eq!(session.client_secret.value.as_str(), "ek_session_secret");
    assert_eq!(session.client_secret.expires_at, Some(1711475133));
    assert_eq!(session.extra["instructions"], "Speak briefly.");
    assert_eq!(
        session.request_id().unwrap().as_str(),
        "req_realtime_session"
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/realtime/sessions");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-realtime",
            "modalities": ["audio", "text"],
            "instructions": "Speak briefly."
        })
    );
}

#[test]
fn realtime_calls_hangup_posts_empty_body_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("x-request-id", "req_realtime_hangup")],
        Bytes::new(),
    );
    let client = client_with(mock.clone());

    block_on(client.realtime().calls().hangup("call_123")).unwrap();

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/realtime/calls/call_123/hangup");
    assert!(request.body().is_none());

    let error = block_on(client.realtime().calls().hangup("")).unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn realtime_calls_create_posts_sdp_offer_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_bytes(
        201,
        &[
            ("x-request-id", "req_realtime_call"),
            ("location", "/v1/realtime/calls/call_123"),
            ("content-type", "application/sdp"),
        ],
        "v=0\r\ns=answer\r\n",
    );
    let client = client_with(mock.clone());

    let answer: RealtimeCallSdpAnswer = block_on(
        client.realtime().calls().create(
            CreateRealtimeCallRequest::builder()
                .sdp("v=0\r\ns=offer\r\n")
                .body_format(RealtimeCallBodyFormat::Sdp)
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(answer.sdp, "v=0\r\ns=answer\r\n");
    assert_eq!(
        answer.location.as_deref(),
        Some("/v1/realtime/calls/call_123")
    );
    assert_eq!(answer.request_id().unwrap().as_str(), "req_realtime_call");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/realtime/calls");
    assert_eq!(request.header("content-type"), Some("application/sdp"));
    assert_eq!(request.body().unwrap(), b"v=0\r\ns=offer\r\n");

    let missing_sdp = CreateRealtimeCallRequest::builder()
        .body_format(RealtimeCallBodyFormat::Sdp)
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_sdp.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_sdp = CreateRealtimeCallRequest::builder()
        .sdp(" ")
        .body_format(RealtimeCallBodyFormat::Sdp)
        .build()
        .unwrap_err();
    assert!(matches!(empty_sdp.kind(), ErrorKind::InvalidConfig { .. }));
    let unsupported_session = CreateRealtimeCallRequest::builder()
        .sdp("v=0\r\ns=offer\r\n")
        .session(
            RealtimeSessionConfig::builder("realtime")
                .model("gpt-realtime")
                .build()
                .unwrap(),
        )
        .body_format(RealtimeCallBodyFormat::Sdp)
        .build()
        .unwrap_err();
    assert!(matches!(
        unsupported_session.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn realtime_calls_create_posts_multipart_sdp_and_session_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_bytes(
        201,
        &[("x-request-id", "req_realtime_call_multipart")],
        "v=0\r\ns=answer\r\n",
    );
    let client = client_with(mock.clone());

    let session = RealtimeSessionConfig::builder("realtime")
        .model("gpt-realtime")
        .extra("instructions", json!("Answer briefly."))
        .build()
        .unwrap();
    let answer = block_on(
        client.realtime().calls().create(
            CreateRealtimeCallRequest::builder()
                .sdp("v=0\r\ns=offer\r\n")
                .session(session)
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(answer.sdp, "v=0\r\ns=answer\r\n");
    assert_eq!(
        answer.request_id().unwrap().as_str(),
        "req_realtime_call_multipart"
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/realtime/calls");
    let content_type = request.header("content-type").unwrap();
    assert!(content_type.starts_with("multipart/form-data; boundary="));

    let body = String::from_utf8(collect_request_body(request).to_vec()).unwrap();
    assert!(body.contains("Content-Disposition: form-data; name=\"sdp\""));
    assert!(body.contains("Content-Type: application/sdp"));
    assert!(body.contains("v=0\r\ns=offer\r\n"));
    assert!(body.contains("Content-Disposition: form-data; name=\"session\""));
    assert!(body.contains("Content-Type: application/json"));
    assert!(body.contains(
        "{\"type\":\"realtime\",\"model\":\"gpt-realtime\",\"instructions\":\"Answer briefly.\"}"
    ));
}

#[test]
fn realtime_calls_reject_posts_empty_body_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("x-request-id", "req_realtime_reject")],
        Bytes::new(),
    );
    let client = client_with(mock.clone());

    block_on(client.realtime().calls().reject("call_123")).unwrap();

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/realtime/calls/call_123/reject");
    assert!(request.body().is_none());

    let error = block_on(client.realtime().calls().reject("")).unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn realtime_calls_reject_with_status_code_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("x-request-id", "req_realtime_reject_status")],
        Bytes::new(),
    );
    let client = client_with(mock.clone());

    let request = RejectRealtimeCallRequest::builder()
        .status_code(486)
        .build()
        .unwrap();
    block_on(client.realtime().calls().reject_with("call_123", request)).unwrap();

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/realtime/calls/call_123/reject");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "status_code": 486
        })
    );
}

#[test]
fn realtime_calls_refer_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_bytes(200, &[("x-request-id", "req_realtime_refer")], Bytes::new());
    let client = client_with(mock.clone());

    let request = CreateRealtimeCallReferRequest::builder()
        .target_uri("tel:+14155550123")
        .build()
        .unwrap();
    block_on(client.realtime().calls().refer("call_123", request)).unwrap();

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/realtime/calls/call_123/refer");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "target_uri": "tel:+14155550123"
        })
    );

    let missing_target = CreateRealtimeCallReferRequest::builder()
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_target.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_target = CreateRealtimeCallReferRequest::builder()
        .target_uri(" ")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_target.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
    let empty_call = CreateRealtimeCallReferRequest::builder()
        .target_uri("tel:+14155550123")
        .build()
        .unwrap();
    let error = block_on(client.realtime().calls().refer("", empty_call)).unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn realtime_calls_accept_posts_session_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("x-request-id", "req_realtime_accept")],
        Bytes::new(),
    );
    let client = client_with(mock.clone());

    let request = CreateRealtimeSessionRequest::builder()
        .model("gpt-realtime")
        .extra("type", json!("realtime"))
        .extra("instructions", json!("Answer briefly."))
        .build()
        .unwrap();
    block_on(client.realtime().calls().accept("call_123", request)).unwrap();

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/realtime/calls/call_123/accept");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-realtime",
            "type": "realtime",
            "instructions": "Answer briefly."
        })
    );

    let empty_call = CreateRealtimeSessionRequest::builder()
        .model("gpt-realtime")
        .build()
        .unwrap();
    let error = block_on(client.realtime().calls().accept("", empty_call)).unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn realtime_transcription_sessions_create_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_realtime_transcription_session")],
        json!({
            "id": "sess_transcription",
            "object": "realtime.transcription_session",
            "modalities": ["audio", "text"],
            "input_audio_format": "pcm16",
            "input_audio_transcription": {
                "model": "gpt-4o-transcribe",
                "language": null,
                "prompt": ""
            },
            "client_secret": null
        }),
    );
    let client = client_with(mock.clone());

    let session: RealtimeTranscriptionSession = block_on(
        client.realtime().transcription_sessions().create(
            CreateRealtimeTranscriptionSessionRequest::builder()
                .extra(
                    "input_audio_transcription",
                    json!({
                        "model": "gpt-4o-transcribe",
                        "language": "en"
                    }),
                )
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(session.id, Some("sess_transcription".to_string()));
    assert_eq!(
        session.object,
        Some("realtime.transcription_session".to_string())
    );
    assert!(session.client_secret.is_none());
    assert_eq!(session.extra["input_audio_format"], "pcm16");
    assert_eq!(
        session.request_id().unwrap().as_str(),
        "req_realtime_transcription_session"
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/realtime/transcription_sessions");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "input_audio_transcription": {
                "model": "gpt-4o-transcribe",
                "language": "en"
            }
        })
    );
}

#[test]
fn realtime_translation_client_secrets_create_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_realtime_translation_secret")],
        json!({
            "value": "ek_translation_secret",
            "expires_at": 1756310470,
            "session": {
                "id": "sess_translation",
                "type": "translation",
                "expires_at": 1756310470,
                "model": "gpt-realtime-translate",
                "audio": {
                    "output": {
                        "language": "es"
                    }
                }
            }
        }),
    );
    let client = client_with(mock.clone());

    let secret: RealtimeTranslationClientSecret = block_on(
        client.realtime().translations().client_secrets().create(
            CreateRealtimeTranslationClientSecretRequest::builder()
                .session(
                    CreateRealtimeTranslationSessionRequest::builder()
                        .model("gpt-realtime-translate")
                        .extra("audio", json!({"output": {"language": "es"}}))
                        .build()
                        .unwrap(),
                )
                .extra(
                    "expires_after",
                    json!({
                        "anchor": "created_at",
                        "seconds": 600
                    }),
                )
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(secret.value.as_str(), "ek_translation_secret");
    assert_eq!(secret.expires_at, 1756310470);
    assert_eq!(secret.session["type"], "translation");
    assert_eq!(
        secret.request_id().unwrap().as_str(),
        "req_realtime_translation_secret"
    );

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/realtime/translations/client_secrets");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "session": {
                "model": "gpt-realtime-translate",
                "audio": {
                    "output": {
                        "language": "es"
                    }
                }
            },
            "expires_after": {
                "anchor": "created_at",
                "seconds": 600
            }
        })
    );
}

#[test]
fn realtime_client_secret_builders_reject_missing_required_values() {
    let missing_session = CreateRealtimeClientSecretRequest::builder()
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_session.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_type = RealtimeSessionConfig::builder("").build().unwrap_err();
    assert!(matches!(empty_type.kind(), ErrorKind::InvalidConfig { .. }));

    let null_extra = RealtimeSessionConfig::builder("realtime")
        .extra("model", json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(null_extra.kind(), ErrorKind::InvalidConfig { .. }));

    let missing_realtime_session_model =
        CreateRealtimeSessionRequest::builder().build().unwrap_err();
    assert!(matches!(
        missing_realtime_session_model.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_realtime_session_extra = CreateRealtimeSessionRequest::builder()
        .model("gpt-realtime")
        .extra("", json!("bad"))
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_realtime_session_extra.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_transcription_session_extra = CreateRealtimeTranscriptionSessionRequest::builder()
        .extra("", json!("bad"))
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_transcription_session_extra.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_translation_session_model = CreateRealtimeTranslationSessionRequest::builder()
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_translation_session_model.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_translation_client_secret_session =
        CreateRealtimeTranslationClientSecretRequest::builder()
            .build()
            .unwrap_err();
    assert!(matches!(
        missing_translation_client_secret_session.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_delete_deletes_v1_responses_by_id() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_delete")],
        json!({
            "id": "resp_123",
            "object": "response",
            "deleted": true
        }),
    );
    let client = client_with(mock.clone());

    let deletion: ResponseDeletion = block_on(client.responses().delete("resp_123")).unwrap();

    assert_eq!(deletion.id, "resp_123");
    assert_eq!(deletion.object, "response");
    assert!(deletion.deleted);
    assert_eq!(deletion.request_id().unwrap().as_str(), "req_delete");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Delete);
    assert_eq!(request.path(), "/v1/responses/resp_123");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    assert!(request.body().is_none());
}

#[test]
fn response_cancel_posts_to_documented_path_and_parses_response() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_cancel")],
        json!({
            "id": "resp_123",
            "object": "response",
            "model": "gpt-5.1",
            "output": [],
            "status": "cancelled"
        }),
    );
    let client = client_with(mock.clone());

    let response = block_on(client.responses().cancel("resp_123")).unwrap();

    assert_eq!(response.id, "resp_123");
    assert_eq!(response.request_id().unwrap().as_str(), "req_cancel");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/responses/resp_123/cancel");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    assert!(request.body().is_none());
}

#[test]
fn response_delete_rejects_empty_response_id() {
    let mock = MockTransport::default();
    let client = client_with(mock);

    let error = block_on(client.responses().delete("")).unwrap_err();

    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));

    let cancel_error = block_on(client.responses().cancel("")).unwrap_err();
    assert!(matches!(
        cancel_error.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_list_input_items_gets_v1_response_input_items() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_input_items")],
        json!({
            "object": "list",
            "data": [
                {
                    "id": "msg_123",
                    "type": "message",
                    "role": "user",
                    "content": [
                        {
                            "type": "input_text",
                            "text": "Say hello"
                        }
                    ]
                }
            ],
            "first_id": "msg_123",
            "last_id": "msg_123",
            "has_more": false
        }),
    );
    let client = client_with(mock.clone());

    let page: ResponseInputItemsPage =
        block_on(client.responses().list_input_items("resp_123")).unwrap();

    assert_eq!(page.object, "list");
    assert_eq!(page.first_id.as_deref(), Some("msg_123"));
    assert_eq!(page.last_id.as_deref(), Some("msg_123"));
    assert!(!page.has_more);
    assert_eq!(page.request_id().unwrap().as_str(), "req_input_items");
    match &page.data[0] {
        ResponseInputItem::Message(message) => {
            assert_eq!(message.id, "msg_123");
            assert_eq!(message.role, "user");
            assert_eq!(message.input_text(), "Say hello");
        }
        other => panic!("expected message input item, got {other:?}"),
    }

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Get);
    assert_eq!(request.path(), "/v1/responses/resp_123/input_items");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer sk-test-secret")
    );
    assert!(request.body().is_none());
}

#[test]
fn response_list_input_items_rejects_empty_response_id() {
    let mock = MockTransport::default();
    let client = client_with(mock);

    let error = block_on(client.responses().list_input_items("")).unwrap_err();

    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn response_input_tokens_count_posts_json_to_documented_path() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_input_tokens")],
        json!({
            "object": "response.input_tokens",
            "input_tokens": 42
        }),
    );
    let client = client_with(mock.clone());

    let tokens: ResponseInputTokens = block_on(
        client.responses().count_input_tokens(
            CreateResponseInputTokensRequest::builder()
                .model("gpt-5.1")
                .input("Measure this")
                .extra("truncation", json!("auto"))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(tokens.object, "response.input_tokens");
    assert_eq!(tokens.input_tokens, 42);
    assert_eq!(tokens.request_id().unwrap().as_str(), "req_input_tokens");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/responses/input_tokens");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Measure this",
            "truncation": "auto"
        })
    );
}

#[test]
fn response_compact_posts_json_to_documented_path_and_preserves_output() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_compact")],
        json!({
            "id": "resp_compact_123",
            "object": "response.compaction",
            "created_at": 1780849000,
            "output": [
                {
                    "id": "msg_123",
                    "type": "message",
                    "role": "user",
                    "content": [
                        {
                            "type": "input_text",
                            "text": "A long conversation"
                        }
                    ]
                },
                {
                    "id": "comp_123",
                    "type": "compaction",
                    "summary": "Compacted context"
                }
            ],
            "usage": {
                "input_tokens": 1200,
                "output_tokens": 80,
                "total_tokens": 1280,
                "input_tokens_details": {
                    "cached_tokens": 256
                },
                "output_tokens_details": {
                    "reasoning_tokens": 16
                }
            }
        }),
    );
    let client = client_with(mock.clone());

    let compaction: ResponseCompaction = block_on(
        client.responses().compact(
            CompactResponseRequest::builder()
                .model("gpt-5.1")
                .input("A long conversation")
                .previous_response_id("resp_previous")
                .extra("service_tier", json!("default"))
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    assert_eq!(compaction.id, "resp_compact_123");
    assert_eq!(compaction.object, "response.compaction");
    assert_eq!(compaction.created_at, 1780849000);
    assert_eq!(compaction.output.len(), 2);
    assert_eq!(compaction.output[1]["type"], "compaction");
    assert_eq!(compaction.usage.input_tokens, 1200);
    assert_eq!(compaction.usage.total_tokens, 1280);
    assert_eq!(
        compaction
            .usage
            .input_tokens_details
            .get("cached_tokens")
            .and_then(serde_json::Value::as_u64),
        Some(256)
    );
    assert_eq!(
        compaction
            .usage
            .output_tokens_details
            .get("reasoning_tokens")
            .and_then(serde_json::Value::as_u64),
        Some(16)
    );
    assert_eq!(compaction.request_id().unwrap().as_str(), "req_compact");

    let request = mock.first_request();
    assert_eq!(request.method(), HttpMethod::Post);
    assert_eq!(request.path(), "/v1/responses/compact");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "A long conversation",
            "previous_response_id": "resp_previous",
            "service_tier": "default"
        })
    );
}

#[test]
fn response_count_and_compact_builders_reject_invalid_values() {
    let missing_count_input = CreateResponseInputTokensRequest::builder()
        .model("gpt-5.1")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_count_input.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_count_model = CreateResponseInputTokensRequest::builder()
        .model("")
        .input("Measure this")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_count_model.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_count_extra = CreateResponseInputTokensRequest::builder()
        .input("Measure this")
        .extra("truncation", json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(
        null_count_extra.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let missing_compact_model = CompactResponseRequest::builder()
        .input("A long conversation")
        .build()
        .unwrap_err();
    assert!(matches!(
        missing_compact_model.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let empty_previous_response_id = CompactResponseRequest::builder()
        .model("gpt-5.1")
        .previous_response_id("")
        .build()
        .unwrap_err();
    assert!(matches!(
        empty_previous_response_id.kind(),
        ErrorKind::InvalidConfig { .. }
    ));

    let null_compact_extra = CompactResponseRequest::builder()
        .model("gpt-5.1")
        .extra("service_tier", json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(
        null_compact_extra.kind(),
        ErrorKind::InvalidConfig { .. }
    ));
}

#[test]
fn response_retrieve_retries_transient_status_and_honors_retry_after() {
    let mock = MockTransport::default();
    mock.push_json(
        200,
        &[("x-request-id", "req_retry_success")],
        json!({
            "id": "resp_123",
            "object": "response",
            "model": "gpt-5.1",
            "output": []
        }),
    );
    mock.push_json(
        429,
        &[("retry-after", "2"), ("x-request-id", "req_retry_limited")],
        json!({
            "error": {
                "message": "Rate limit reached",
                "type": "rate_limit_error"
            }
        }),
    );
    let sleeper = RecordingSleeper::default();
    let client = client_with_config(mock.clone(), config_with_retry(2, sleeper.clone()));

    let response = block_on(client.responses().retrieve("resp_123")).unwrap();

    assert_eq!(response.id, "resp_123");
    assert_eq!(mock.request_count(), 2);
    assert_eq!(sleeper.durations(), vec![Duration::from_secs(2)]);
}

#[test]
fn response_retrieve_retry_exhaustion_preserves_attempt_count_and_last_error() {
    let mock = MockTransport::default();
    mock.push_json(
        500,
        &[("x-request-id", "req_second")],
        json!({
            "error": {
                "message": "server still failed",
                "type": "server_error"
            }
        }),
    );
    mock.push_json(
        500,
        &[("x-request-id", "req_first")],
        json!({
            "error": {
                "message": "server failed",
                "type": "server_error"
            }
        }),
    );
    let sleeper = RecordingSleeper::default();
    let client = client_with_config(mock.clone(), config_with_retry(1, sleeper.clone()));

    let error = block_on(client.responses().retrieve("resp_123")).unwrap_err();

    match error.kind() {
        ErrorKind::RetryExhausted(details) => {
            assert_eq!(details.attempts, 2);
            match details.last_error.kind() {
                ErrorKind::Api(api) => {
                    assert_eq!(api.status, 500);
                    assert_eq!(api.request_id.as_ref().unwrap().as_str(), "req_second");
                    assert_eq!(api.error.message, "server still failed");
                }
                other => panic!("expected last API error, got {other:?}"),
            }
        }
        other => panic!("expected retry exhaustion, got {other:?}"),
    }
    assert_eq!(mock.request_count(), 2);
    assert_eq!(sleeper.durations(), vec![Duration::from_millis(10)]);
}

#[test]
fn response_create_does_not_retry_non_idempotent_post_without_explicit_strategy() {
    let mock = MockTransport::default();
    mock.push_json(
        500,
        &[("x-request-id", "req_create_failed")],
        json!({
            "error": {
                "message": "server failed",
                "type": "server_error"
            }
        }),
    );
    let sleeper = RecordingSleeper::default();
    let client = client_with_config(mock.clone(), config_with_retry(2, sleeper.clone()));

    let error = block_on(
        client.responses().create(
            CreateResponseRequest::builder()
                .model("gpt-5.1")
                .input("Say hello")
                .build()
                .unwrap(),
        ),
    )
    .unwrap_err();

    assert!(matches!(error.kind(), ErrorKind::Api(_)));
    assert_eq!(mock.request_count(), 1);
    assert!(sleeper.durations().is_empty());
}

#[test]
fn retry_policy_only_retries_documented_transient_statuses_and_respects_retry_after() {
    let policy = RetryPolicy::default();
    assert_eq!(
        policy.classify_status(408, &HeaderMap::new()),
        RetryDecision::RetryAfter(None)
    );
    assert_eq!(
        policy.classify_status(409, &HeaderMap::new()),
        RetryDecision::RetryAfter(None)
    );
    assert_eq!(
        policy.classify_status(429, &HeaderMap::from_pairs([("retry-after", "2")])),
        RetryDecision::RetryAfter(Some(std::time::Duration::from_secs(2)))
    );
    assert_eq!(
        policy.classify_status(500, &HeaderMap::new()),
        RetryDecision::RetryAfter(None)
    );
    assert_eq!(
        policy.classify_status(400, &HeaderMap::new()),
        RetryDecision::DoNotRetry
    );
}

#[test]
fn response_stream_decodes_sse_events_incrementally() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("content-type", "text/event-stream")],
        concat!(
            "event: response.output_text.delta\n",
            "data: {\"type\":\"response.output_text.delta\",\"delta\":\"hel\"}\n\n",
            ": keepalive\n\n",
            "event: response.output_text.delta\n",
            "data: {\"type\":\"response.output_text.delta\",\"delta\":\"lo\"}\n\n",
            "event: response.completed\n",
            "data: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_123\",\"object\":\"response\",\"model\":\"gpt-5.1\",\"output\":[]}}\n\n"
        ),
    );
    let client = client_with(mock.clone());

    let mut stream = block_on(
        client.responses().create_stream(
            CreateResponseRequest::builder()
                .model("gpt-5.1")
                .input("Say hello")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    let first = block_on(stream.next()).unwrap().unwrap();
    let second = block_on(stream.next()).unwrap().unwrap();
    let third = block_on(stream.next()).unwrap().unwrap();
    assert_eq!(first.event_type(), "response.output_text.delta");
    assert_eq!(first.output_text_delta(), Some("hel"));
    assert_eq!(second.output_text_delta(), Some("lo"));
    match third.event {
        ResponseStreamEvent::Completed { response } => assert_eq!(response.id, "resp_123"),
        other => panic!("expected completed event, got {other:?}"),
    }
    assert!(block_on(stream.next()).is_none());

    let request = mock.first_request();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({"model":"gpt-5.1","input":"Say hello","stream":true})
    );
}

#[test]
fn response_stream_request_serializes_stream_options() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("content-type", "text/event-stream")],
        "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_123\",\"object\":\"response\",\"model\":\"gpt-5.1\",\"output\":[]}}\n\n",
    );
    let client = client_with(mock.clone());

    let _stream = block_on(
        client.responses().create_stream(
            CreateResponseRequest::builder()
                .model("gpt-5.1")
                .input("Say hello")
                .stream_options(StreamOptions::builder().include_obfuscation(false).build())
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    let request = mock.first_request();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(request.body().unwrap()).unwrap(),
        json!({
            "model": "gpt-5.1",
            "input": "Say hello",
            "stream": true,
            "stream_options": {
                "include_obfuscation": false
            }
        })
    );
}

#[test]
fn response_stream_surfaces_malformed_event_as_structured_stream_error() {
    let mock = MockTransport::default();
    mock.push_bytes(
        200,
        &[("content-type", "text/event-stream")],
        "event: response.output_text.delta\ndata: {bad json}\n\n",
    );
    let client = client_with(mock);

    let mut stream = block_on(
        client.responses().create_stream(
            CreateResponseRequest::builder()
                .model("gpt-5.1")
                .input("Say hello")
                .build()
                .unwrap(),
        ),
    )
    .unwrap();

    let error = block_on(stream.next()).unwrap().unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::Streaming { .. }));
}

#[test]
fn request_builder_rejects_missing_required_fields() {
    let error = CreateResponseRequest::builder()
        .model("gpt-5.1")
        .build()
        .unwrap_err();

    assert!(matches!(error.kind(), ErrorKind::InvalidConfig { .. }));
}

#[test]
fn stream_body_is_not_fully_buffered_before_first_event() {
    let body = stream::iter(vec![
        Ok(Bytes::from_static(
            b"event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"delta\":\"a\"}\n\n",
        )),
        Ok(Bytes::from_static(
            b"event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"delta\":\"b\"}\n\n",
        )),
    ]);
    let response = HttpResponse::from_stream(200, [("content-type", "text/event-stream")], body);
    let mut stream = linger_openai_sdk::stream::SseStream::new(response.into_body_stream());

    let first = block_on(stream.next()).unwrap().unwrap();
    assert_eq!(
        first.event_type.as_deref(),
        Some("response.output_text.delta")
    );
    assert_eq!(
        first.data,
        "{\"type\":\"response.output_text.delta\",\"delta\":\"a\"}"
    );
}
