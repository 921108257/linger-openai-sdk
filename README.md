# linger-openai-sdk

Rust-native SDK for OpenAI APIs.

This crate is built from the repository ADRs in `docs/adr/`:

- runtime-neutral core request, response, error, and streaming types
- default `reqwest` transport behind feature flags
- structured non-exhaustive errors
- redacted diagnostics by default
- incremental SSE streaming
- focused tests for request construction, error parsing, retry classification, and streaming decode

## Implemented API Surface

Initial API coverage focuses on the current Responses API:

- `GET /v1/models` via `client.models().list()`
- `GET /v1/models/{model}` via `client.models().retrieve(...)`
- `DELETE /v1/models/{model}` via `client.models().delete(...)`
- `POST /v1/videos` via `client.videos().create(...)`
- `POST /v1/videos/edits` via `client.videos().edit(...)`
- `POST /v1/videos/extensions` via `client.videos().extend(...)`
- `GET /v1/videos` via `client.videos().list()`
- `GET /v1/videos/{video_id}` via `client.videos().retrieve(...)`
- `DELETE /v1/videos/{video_id}` via `client.videos().delete(...)`
- streaming `GET /v1/videos/{video_id}/content` via `client.videos().content(...)`
- `POST /v1/videos/{video_id}/remix` via `client.videos().remix(...)`
- `GET /v1/videos/characters/{character_id}` via `client.videos().characters().retrieve(...)`
- `POST /v1/chatkit/sessions` via `client.chatkit().sessions().create(...)`
- `POST /v1/chatkit/sessions/{session_id}/cancel` via `client.chatkit().sessions().cancel(...)`
- `GET /v1/chatkit/threads` via `client.chatkit().threads().list()`
- `GET /v1/chatkit/threads/{thread_id}/items` via `client.chatkit().threads().list_items(...)`
- `GET /v1/chatkit/threads/{thread_id}` via `client.chatkit().threads().retrieve(...)`
- `DELETE /v1/chatkit/threads/{thread_id}` via `client.chatkit().threads().delete(...)`
- `POST /v1/skills` via `client.skills().create(...)`
- `GET /v1/skills` via `client.skills().list()`
- `GET /v1/skills/{skill_id}` via `client.skills().retrieve(...)`
- `POST /v1/skills/{skill_id}` via `client.skills().update(...)`
- `DELETE /v1/skills/{skill_id}` via `client.skills().delete(...)`
- streaming `GET /v1/skills/{skill_id}/content` via `client.skills().content(...)`
- `POST /v1/skills/{skill_id}/versions` via `client.skills().versions(...).create(...)`
- `GET /v1/skills/{skill_id}/versions` via `client.skills().versions(...).list()`
- `GET /v1/skills/{skill_id}/versions/{version}` via `client.skills().versions(...).retrieve(...)`
- `DELETE /v1/skills/{skill_id}/versions/{version}` via `client.skills().versions(...).delete(...)`
- streaming `GET /v1/skills/{skill_id}/versions/{version}/content` via `client.skills().versions(...).content(...)`
- `POST /v1/files` via `client.files().create(...)`
- `GET /v1/files` via `client.files().list()`
- `GET /v1/files/{file_id}` via `client.files().retrieve(...)`
- `DELETE /v1/files/{file_id}` via `client.files().delete(...)`
- streaming `GET /v1/files/{file_id}/content` via `client.files().content(...)`
- `POST /v1/uploads` via `client.uploads().create(...)`
- `POST /v1/uploads/{upload_id}/parts` via `client.uploads().parts(...).create(...)`
- `POST /v1/uploads/{upload_id}/complete` via `client.uploads().complete(...)`
- `POST /v1/uploads/{upload_id}/cancel` via `client.uploads().cancel(...)`
- `POST /v1/vector_stores` via `client.vector_stores().create(...)`
- `GET /v1/vector_stores` via `client.vector_stores().list()`
- `GET /v1/vector_stores/{vector_store_id}` via `client.vector_stores().retrieve(...)`
- `POST /v1/vector_stores/{vector_store_id}` via `client.vector_stores().modify(...)`
- `POST /v1/vector_stores/{vector_store_id}/search` via `client.vector_stores().search(...)`
- `DELETE /v1/vector_stores/{vector_store_id}` via `client.vector_stores().delete(...)`
- `POST /v1/vector_stores/{vector_store_id}/files` via `client.vector_stores().files(...).create(...)`
- `GET /v1/vector_stores/{vector_store_id}/files` via `client.vector_stores().files(...).list()`
- `GET /v1/vector_stores/{vector_store_id}/files/{file_id}` via `client.vector_stores().files(...).retrieve(...)`
- `POST /v1/vector_stores/{vector_store_id}/files/{file_id}` via `client.vector_stores().files(...).modify(...)`
- `GET /v1/vector_stores/{vector_store_id}/files/{file_id}/content` via `client.vector_stores().files(...).content(...)`
- `DELETE /v1/vector_stores/{vector_store_id}/files/{file_id}` via `client.vector_stores().files(...).delete(...)`
- `POST /v1/vector_stores/{vector_store_id}/file_batches` via `client.vector_stores().file_batches(...).create(...)`
- `GET /v1/vector_stores/{vector_store_id}/file_batches/{batch_id}` via `client.vector_stores().file_batches(...).retrieve(...)`
- `POST /v1/vector_stores/{vector_store_id}/file_batches/{batch_id}/cancel` via `client.vector_stores().file_batches(...).cancel(...)`
- `GET /v1/vector_stores/{vector_store_id}/file_batches/{batch_id}/files` via `client.vector_stores().file_batches(...).list_files(...)`
- `POST /v1/batches` via `client.batches().create(...)`
- `GET /v1/batches` via `client.batches().list()`
- `GET /v1/batches/{batch_id}` via `client.batches().retrieve(...)`
- `POST /v1/batches/{batch_id}/cancel` via `client.batches().cancel(...)`
- `POST /v1/fine_tuning/jobs` via `client.fine_tuning().jobs().create(...)`
- `GET /v1/fine_tuning/jobs` via `client.fine_tuning().jobs().list()`
- `GET /v1/fine_tuning/jobs/{fine_tuning_job_id}` via `client.fine_tuning().jobs().retrieve(...)`
- `GET /v1/fine_tuning/jobs/{fine_tuning_job_id}/events` via `client.fine_tuning().jobs().list_events(...)`
- `GET /v1/fine_tuning/jobs/{fine_tuning_job_id}/checkpoints` via `client.fine_tuning().jobs().list_checkpoints(...)`
- `POST /v1/fine_tuning/jobs/{fine_tuning_job_id}/cancel` via `client.fine_tuning().jobs().cancel(...)`
- `POST /v1/fine_tuning/jobs/{fine_tuning_job_id}/pause` via `client.fine_tuning().jobs().pause(...)`
- `POST /v1/fine_tuning/jobs/{fine_tuning_job_id}/resume` via `client.fine_tuning().jobs().resume(...)`
- `POST /v1/fine_tuning/alpha/graders/run` via `client.fine_tuning().alpha().graders().run(...)`
- `POST /v1/fine_tuning/alpha/graders/validate` via `client.fine_tuning().alpha().graders().validate(...)`
- `POST /v1/fine_tuning/checkpoints/{fine_tuned_model_checkpoint}/permissions` via `client.fine_tuning().checkpoints().permissions(...).create(...)`
- `GET /v1/fine_tuning/checkpoints/{fine_tuned_model_checkpoint}/permissions` via `client.fine_tuning().checkpoints().permissions(...).list()`
- deprecated `GET /v1/fine_tuning/checkpoints/{fine_tuned_model_checkpoint}/permissions` via `client.fine_tuning().checkpoints().permissions(...).retrieve()`
- `DELETE /v1/fine_tuning/checkpoints/{fine_tuned_model_checkpoint}/permissions/{permission_id}` via `client.fine_tuning().checkpoints().permissions(...).delete(...)`
- `POST /v1/images/generations` via `client.images().generate(...)`
- `POST /v1/images/edits` via `client.images().edit(...)`
- `POST /v1/images/variations` via `client.images().variation(...)`
- streaming `POST /v1/audio/speech` via `client.audio().speech().create(...)`
- `POST /v1/audio/transcriptions` via `client.audio().transcriptions().create(...)`
- `POST /v1/audio/transcriptions` with `include[]=logprobs` via `CreateTranscriptionRequest::builder().include_logprobs()`
- `POST /v1/audio/transcriptions` with timestamp granularities via `CreateTranscriptionRequest::builder().timestamp_granularity(...)`
- `POST /v1/audio/transcriptions` with auto chunking via `CreateTranscriptionRequest::builder().chunking_strategy_auto()`
- `POST /v1/audio/transcriptions` with known speaker hints via `CreateTranscriptionRequest::builder().known_speaker_name(...)`
- `POST /v1/audio/translations` via `client.audio().translations().create(...)`
- `POST /v1/audio/voice_consents` via `client.audio().voice_consents().create(...)`
- `GET /v1/audio/voice_consents` via `client.audio().voice_consents().list()`
- `GET /v1/audio/voice_consents` with query parameters via `client.audio().voice_consents().list_with(...)`
- `GET /v1/audio/voice_consents/{voice_consent_id}` via `client.audio().voice_consents().retrieve(...)`
- `POST /v1/audio/voice_consents/{voice_consent_id}` via `client.audio().voice_consents().update(...)`
- `DELETE /v1/audio/voice_consents/{voice_consent_id}` via `client.audio().voice_consents().delete(...)`
- `POST /v1/audio/voices` via `client.audio().voices().create(...)`
- `POST /v1/completions` via `client.completions().create(...)`
- streaming `POST /v1/completions` via `client.completions().create_stream(...)`
- `POST /v1/chat/completions` via `client.chat().completions().create(...)`
- `GET /v1/chat/completions` via `client.chat().completions().list()`
- `GET /v1/chat/completions/{completion_id}` via `client.chat().completions().retrieve(...)`
- `POST /v1/chat/completions/{completion_id}` via `client.chat().completions().modify(...)`
- `DELETE /v1/chat/completions/{completion_id}` via `client.chat().completions().delete(...)`
- `GET /v1/chat/completions/{completion_id}/messages` via `client.chat().completions().messages().list(...)`
- `POST /v1/embeddings` via `client.embeddings().create(...)`
- `POST /v1/moderations` via `client.moderations().create(...)`
- `POST /v1/containers` via `client.containers().create(...)`
- `GET /v1/containers` via `client.containers().list()`
- `GET /v1/containers/{container_id}` via `client.containers().retrieve(...)`
- `DELETE /v1/containers/{container_id}` via `client.containers().delete(...)`
- `POST /v1/containers/{container_id}/files` via `client.containers().files(...).create(...)`
- `GET /v1/containers/{container_id}/files` via `client.containers().files(...).list()`
- `GET /v1/containers/{container_id}/files/{file_id}` via `client.containers().files(...).retrieve(...)`
- `DELETE /v1/containers/{container_id}/files/{file_id}` via `client.containers().files(...).delete(...)`
- streaming `GET /v1/containers/{container_id}/files/{file_id}/content` via `client.containers().files(...).content(...)`
- `POST /v1/evals` via `client.evals().create(...)`
- `GET /v1/evals` via `client.evals().list()`
- `GET /v1/evals/{eval_id}` via `client.evals().retrieve(...)`
- `POST /v1/evals/{eval_id}` via `client.evals().modify(...)`
- `DELETE /v1/evals/{eval_id}` via `client.evals().delete(...)`
- `POST /v1/evals/{eval_id}/runs` via `client.evals().runs(...).create(...)`
- `GET /v1/evals/{eval_id}/runs` via `client.evals().runs(...).list()`
- `GET /v1/evals/{eval_id}/runs/{run_id}` via `client.evals().runs(...).retrieve(...)`
- `POST /v1/evals/{eval_id}/runs/{run_id}/cancel` via `client.evals().runs(...).cancel(...)`
- `DELETE /v1/evals/{eval_id}/runs/{run_id}` via `client.evals().runs(...).delete(...)`
- `GET /v1/evals/{eval_id}/runs/{run_id}/output_items` via `client.evals().runs(...).output_items(...).list()`
- `GET /v1/evals/{eval_id}/runs/{run_id}/output_items/{output_item_id}` via `client.evals().runs(...).output_items(...).retrieve(...)`
- `POST /v1/realtime/sessions` via `client.realtime().sessions().create(...)`
- `POST /v1/realtime/transcription_sessions` via `client.realtime().transcription_sessions().create(...)`
- `POST /v1/realtime/client_secrets` via `client.realtime().client_secrets().create(...)`
- `POST /v1/realtime/translations/client_secrets` via `client.realtime().translations().client_secrets().create(...)`
- `POST /v1/realtime/calls/{call_id}/accept` via `client.realtime().calls().accept(...)`
- `POST /v1/realtime/calls/{call_id}/hangup` via `client.realtime().calls().hangup(...)`
- `POST /v1/realtime/calls/{call_id}/refer` via `client.realtime().calls().refer(...)`
- `POST /v1/realtime/calls/{call_id}/reject` via `client.realtime().calls().reject(...)`
- `POST /v1/realtime/calls/{call_id}/reject` with `status_code` via `client.realtime().calls().reject_with(...)`
- `POST /v1/conversations` via `client.conversations().create(...)`
- `GET /v1/conversations/{conversation_id}` via `client.conversations().retrieve(...)`
- `POST /v1/conversations/{conversation_id}` via `client.conversations().modify(...)`
- `DELETE /v1/conversations/{conversation_id}` via `client.conversations().delete(...)`
- `POST /v1/conversations/{conversation_id}/items` via `client.conversations().items(...).create(...)`
- `GET /v1/conversations/{conversation_id}/items` via `client.conversations().items(...).list()`
- `GET /v1/conversations/{conversation_id}/items/{item_id}` via `client.conversations().items(...).retrieve(...)`
- `DELETE /v1/conversations/{conversation_id}/items/{item_id}` via `client.conversations().items(...).delete(...)`
- deprecated Assistants v2:
  - `POST /v1/assistants` via `client.assistants().create(...)`
  - `GET /v1/assistants` via `client.assistants().list()`
  - `GET /v1/assistants` with query parameters via `client.assistants().list_with(...)`
  - `GET /v1/assistants/{assistant_id}` via `client.assistants().retrieve(...)`
  - `POST /v1/assistants/{assistant_id}` via `client.assistants().modify(...)`
  - `DELETE /v1/assistants/{assistant_id}` via `client.assistants().delete(...)`
  - `POST /v1/threads` via `client.threads().create(...)`
  - `GET /v1/threads/{thread_id}` via `client.threads().retrieve(...)`
  - `POST /v1/threads/{thread_id}` via `client.threads().modify(...)`
  - `DELETE /v1/threads/{thread_id}` via `client.threads().delete(...)`
  - `POST /v1/threads/runs` via `client.threads().create_and_run(...)`
  - `POST /v1/threads/{thread_id}/messages` via `client.threads().messages(...).create(...)`
  - `GET /v1/threads/{thread_id}/messages` via `client.threads().messages(...).list()`
  - `GET /v1/threads/{thread_id}/messages` with query parameters via `client.threads().messages(...).list_with(...)`
  - `GET /v1/threads/{thread_id}/messages/{message_id}` via `client.threads().messages(...).retrieve(...)`
  - `POST /v1/threads/{thread_id}/messages/{message_id}` via `client.threads().messages(...).modify(...)`
  - `DELETE /v1/threads/{thread_id}/messages/{message_id}` via `client.threads().messages(...).delete(...)`
  - `POST /v1/threads/{thread_id}/runs` via `client.threads().runs(...).create(...)`
  - `POST /v1/threads/{thread_id}/runs` with query parameters via `CreateThreadRunRequest::builder().include_file_search_result_content()`
  - `GET /v1/threads/{thread_id}/runs` via `client.threads().runs(...).list()`
  - `GET /v1/threads/{thread_id}/runs` with query parameters via `client.threads().runs(...).list_with(...)`
  - `GET /v1/threads/{thread_id}/runs/{run_id}` via `client.threads().runs(...).retrieve(...)`
  - `POST /v1/threads/{thread_id}/runs/{run_id}` via `client.threads().runs(...).modify(...)`
  - `POST /v1/threads/{thread_id}/runs/{run_id}/cancel` via `client.threads().runs(...).cancel(...)`
  - `POST /v1/threads/{thread_id}/runs/{run_id}/submit_tool_outputs` via `client.threads().runs(...).submit_tool_outputs(...)`
  - `GET /v1/threads/{thread_id}/runs/{run_id}/steps` via `client.threads().runs(...).steps(...).list()`
  - `GET /v1/threads/{thread_id}/runs/{run_id}/steps` with query parameters via `client.threads().runs(...).steps(...).list_with(...)`
  - `GET /v1/threads/{thread_id}/runs/{run_id}/steps/{step_id}` via `client.threads().runs(...).steps(...).retrieve(...)`
  - `GET /v1/threads/{thread_id}/runs/{run_id}/steps/{step_id}` with query parameters via `client.threads().runs(...).steps(...).retrieve_with(...)`
- `POST /v1/responses` via `client.responses().create(...)`
- streaming `POST /v1/responses` via `client.responses().create_stream(...)`
- `GET /v1/responses/{response_id}` via `client.responses().retrieve(...)`
- `POST /v1/responses/{response_id}/cancel` via `client.responses().cancel(...)`
- `DELETE /v1/responses/{response_id}` via `client.responses().delete(...)`
- `GET /v1/responses/{response_id}/input_items` via `client.responses().list_input_items(...)`
- `POST /v1/responses/input_tokens` via `client.responses().count_input_tokens(...)`
- `POST /v1/responses/compact` via `client.responses().compact(...)`

SDK utilities:

- Standard Webhooks signature verification via `WebhookVerifier`

Official docs consulted:

- `https://platform.openai.com/docs/api-reference/models/list`
- `https://platform.openai.com/docs/api-reference/models/retrieve`
- `https://platform.openai.com/docs/api-reference/models/delete`
- `https://unpkg.com/openai@latest/resources/models.d.ts`
- `https://platform.openai.com/docs/api-reference/files/create`
- `https://platform.openai.com/docs/api-reference/files/list`
- `https://platform.openai.com/docs/api-reference/files/retrieve`
- `https://platform.openai.com/docs/api-reference/files/delete`
- `https://developers.openai.com/api/reference/resources/files/methods/content`
- `https://platform.openai.com/docs/api-reference/uploads/create`
- `https://platform.openai.com/docs/api-reference/uploads/add-part`
- `https://platform.openai.com/docs/api-reference/uploads/complete`
- `https://platform.openai.com/docs/api-reference/uploads/cancel`
- `https://platform.openai.com/docs/api-reference/vector-stores/create`
- `https://platform.openai.com/docs/api-reference/vector-stores/list`
- `https://platform.openai.com/docs/api-reference/vector-stores/retrieve`
- `https://platform.openai.com/docs/api-reference/vector-stores/modify`
- `https://platform.openai.com/docs/api-reference/vector-stores/search`
- `https://platform.openai.com/docs/api-reference/vector-stores/delete`
- `https://unpkg.com/openai@6.8.0/resources/vector-stores/vector-stores.d.ts`
- `https://platform.openai.com/docs/api-reference/vector-stores-files/createFile`
- `https://platform.openai.com/docs/api-reference/vector-stores-files/listFiles`
- `https://platform.openai.com/docs/api-reference/vector-stores-files/getFile`
- `https://platform.openai.com/docs/api-reference/vector-stores-files/updateFileAttributes`
- `https://platform.openai.com/docs/api-reference/vector-stores-files/getFileContent`
- `https://platform.openai.com/docs/api-reference/vector-stores-files/deleteFile`
- `https://unpkg.com/openai@6.8.0/resources/vector-stores/files.d.ts`
- `https://unpkg.com/openai@latest/resources/vector-stores/files.d.ts`
- `https://platform.openai.com/docs/api-reference/vector-stores-file-batches/createBatch`
- `https://platform.openai.com/docs/api-reference/vector-stores-file-batches/getBatch`
- `https://platform.openai.com/docs/api-reference/vector-stores-file-batches/cancelBatch`
- `https://platform.openai.com/docs/api-reference/vector-stores-file-batches/listBatchFiles`
- `https://platform.openai.com/docs/api-reference/batch/create`
- `https://platform.openai.com/docs/api-reference/batch/list`
- `https://platform.openai.com/docs/api-reference/batch/retrieve`
- `https://platform.openai.com/docs/api-reference/batch/cancel`
- `https://platform.openai.com/docs/api-reference/fine-tuning/create`
- `https://platform.openai.com/docs/api-reference/fine-tuning/list`
- `https://platform.openai.com/docs/api-reference/fine-tuning/retrieve`
- `https://platform.openai.com/docs/api-reference/fine-tuning/list-events`
- `https://platform.openai.com/docs/api-reference/fine-tuning/list-checkpoints`
- `https://platform.openai.com/docs/api-reference/fine-tuning/cancel`
- `https://platform.openai.com/docs/api-reference/fine-tuning/pause`
- `https://platform.openai.com/docs/api-reference/fine-tuning/resume`
- `https://unpkg.com/openai@latest/resources/fine-tuning/checkpoints/permissions.d.ts`
- `https://platform.openai.com/docs/api-reference/images/create`
- `https://platform.openai.com/docs/api-reference/images/createEdit`
- `https://platform.openai.com/docs/api-reference/images/createVariation`
- `https://platform.openai.com/docs/api-reference/audio/createSpeech`
- `https://platform.openai.com/docs/api-reference/audio/createTranscription`
- `https://platform.openai.com/docs/api-reference/audio/createTranslation`
- `https://github.com/openai/openai-openapi/blob/master/openapi.yaml`
- `https://platform.openai.com/docs/api-reference/completions/create`
- `https://unpkg.com/openai@latest/resources/completions.d.ts`
- `https://platform.openai.com/docs/api-reference/chat/create`
- `https://platform.openai.com/docs/api-reference/chat/get`
- `https://platform.openai.com/docs/api-reference/chat/list`
- `https://platform.openai.com/docs/api-reference/chat/update`
- `https://platform.openai.com/docs/api-reference/chat/delete`
- `https://platform.openai.com/docs/api-reference/chat/getMessages`
- `https://github.com/openai/openai-openapi/blob/master/openapi.yaml`
- `https://unpkg.com/openai@latest/resources/chat/completions/completions.d.ts`
- `https://unpkg.com/openai@latest/resources/chat/completions/messages.d.ts`
- `https://platform.openai.com/docs/api-reference/embeddings/create`
- `https://platform.openai.com/docs/api-reference/moderations/create`
- `https://platform.openai.com/docs/api-reference/containers/create`
- `https://platform.openai.com/docs/api-reference/containers/list`
- `https://platform.openai.com/docs/api-reference/containers/retrieve`
- `https://platform.openai.com/docs/api-reference/containers/delete`
- `https://platform.openai.com/docs/api-reference/container-files/create`
- `https://platform.openai.com/docs/api-reference/container-files/list`
- `https://platform.openai.com/docs/api-reference/container-files/retrieve`
- `https://platform.openai.com/docs/api-reference/container-files/delete`
- `https://platform.openai.com/docs/api-reference/container-files/content`
- `https://platform.openai.com/docs/api-reference/evals/create`
- `https://platform.openai.com/docs/api-reference/evals/list`
- `https://platform.openai.com/docs/api-reference/evals/retrieve`
- `https://platform.openai.com/docs/api-reference/evals/update`
- `https://platform.openai.com/docs/api-reference/evals/delete`
- `https://platform.openai.com/docs/api-reference/evals/runs/create`
- `https://platform.openai.com/docs/api-reference/evals/runs/list`
- `https://platform.openai.com/docs/api-reference/evals/runs/retrieve`
- `https://platform.openai.com/docs/api-reference/evals/runs/cancel`
- `https://platform.openai.com/docs/api-reference/evals/runs/delete`
- `https://platform.openai.com/docs/api-reference/evals/output-items/list`
- `https://platform.openai.com/docs/api-reference/evals/output-items/retrieve`
- `https://unpkg.com/openai@6.8.0/resources/evals/runs/runs.d.ts`
- `https://unpkg.com/openai@6.8.0/resources/evals/runs/output-items.d.ts`
- `https://platform.openai.com/docs/api-reference/realtime-sessions/create-client-secret`
- `https://platform.openai.com/docs/api-reference/conversations/create`
- `https://platform.openai.com/docs/api-reference/conversations/retrieve`
- `https://platform.openai.com/docs/api-reference/conversations/update`
- `https://platform.openai.com/docs/api-reference/conversations/delete`
- `https://platform.openai.com/docs/api-reference/conversation-items/create`
- `https://platform.openai.com/docs/api-reference/conversation-items/list`
- `https://platform.openai.com/docs/api-reference/conversation-items/retrieve`
- `https://platform.openai.com/docs/api-reference/conversation-items/delete`
- `https://platform.openai.com/docs/api-reference/assistants/createAssistant`
- `https://platform.openai.com/docs/api-reference/assistants/listAssistants`
- `https://platform.openai.com/docs/api-reference/assistants/getAssistant`
- `https://platform.openai.com/docs/api-reference/assistants/modifyAssistant`
- `https://platform.openai.com/docs/api-reference/assistants/deleteAssistant`
- `https://platform.openai.com/docs/api-reference/threads/createThread`
- `https://platform.openai.com/docs/api-reference/threads/getThread`
- `https://platform.openai.com/docs/api-reference/threads/modifyThread`
- `https://platform.openai.com/docs/api-reference/threads/deleteThread`
- `https://platform.openai.com/docs/api-reference/runs/createThreadAndRun`
- `https://platform.openai.com/docs/api-reference/messages/createMessage`
- `https://platform.openai.com/docs/api-reference/messages/listMessages`
- `https://platform.openai.com/docs/api-reference/messages/getMessage`
- `https://platform.openai.com/docs/api-reference/messages/modifyMessage`
- `https://platform.openai.com/docs/api-reference/messages/deleteMessage`
- `https://platform.openai.com/docs/api-reference/runs/createRun`
- `https://platform.openai.com/docs/api-reference/runs/listRuns`
- `https://platform.openai.com/docs/api-reference/runs/getRun`
- `https://platform.openai.com/docs/api-reference/runs/modifyRun`
- `https://platform.openai.com/docs/api-reference/runs/cancelRun`
- `https://platform.openai.com/docs/api-reference/runs/submitToolOutputs`
- `https://platform.openai.com/docs/api-reference/run-steps/listRunSteps`
- `https://platform.openai.com/docs/api-reference/run-steps/getRunStep`
- `https://platform.openai.com/docs/api-reference/responses/create?api-mode=responses`
- `https://platform.openai.com/docs/api-reference/responses/retrieve?api-mode=responses`
- `https://platform.openai.com/docs/api-reference/responses/cancel?api-mode=responses`
- `https://platform.openai.com/docs/api-reference/responses/delete?api-mode=responses`
- `https://platform.openai.com/docs/api-reference/responses/list-input-items?api-mode=responses`
- `https://platform.openai.com/docs/api-reference/responses/input_tokens?api-mode=responses`
- `https://platform.openai.com/docs/api-reference/responses/compact?api-mode=responses`
- `https://developers.openai.com/api/docs/guides/text-generation`
- `https://unpkg.com/openai@latest/resources/responses/input-tokens.d.ts`
- `https://unpkg.com/openai@latest/resources/responses/responses.d.ts`
- `https://platform.openai.com/docs/guides/webhooks`
- `https://github.com/standard-webhooks/standard-webhooks/blob/main/spec/standard-webhooks.md`
- `https://developers.openai.com/api/docs/guides/tools-skills`
- `https://app.stainless.com/api/spec/documented/openai/openapi.documented.yml`

## Example

```rust,no_run
use linger_openai_sdk::{Client, CreateResponseRequest};

# async fn run() -> Result<(), linger_openai_sdk::LingerError> {
let client = Client::new(std::env::var("OPENAI_API_KEY").unwrap())?;
let response = client
    .responses()
    .create(
        CreateResponseRequest::builder()
            .model("gpt-5.1")
            .input("Say hello")
            .build()?,
    )
    .await?;

println!("{}", response.output_text());
# Ok(())
# }
```

## Feature Flags

- `default`: enables `reqwest-transport` and `rustls-tls`
- `reqwest-transport`: enables the default HTTP transport implementation
- `rustls-tls`: enables rustls for reqwest
- `native-tls`: enables native TLS for reqwest

The core transport boundary remains usable without default features by supplying a custom `Transport`.
