use laravel::axum::http::request::Parts;
use laravel::{abort, db};
use rmcp::{
    ErrorData, ServerHandler,
    handler::server::{router::tool::ToolRouter, tool::Extension, wrapper::Parameters},
    model::{CallToolResult, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use super::ToolSession;
use crate::{
    actions::{connections, drafts, exams},
    imports::{self, QuestionInput},
};

type ToolResult = Result<CallToolResult, ErrorData>;
static WRITE_WORKERS: Semaphore = Semaphore::const_new(2);

#[derive(Clone)]
pub(super) struct AtlasTools {
    tool_router: ToolRouter<Self>,
}

#[derive(Deserialize, JsonSchema)]
struct DraftInput {
    title: String,
    description: Option<String>,
    duration_minutes: Option<i32>,
    feedback_mode: Option<String>,
    /// Seconds of countdown before moving to the next question, 0 to 30 (default 3).
    advance_seconds: Option<i32>,
}

#[derive(Deserialize, JsonSchema)]
struct DraftId {
    draft_id: i64,
}

#[derive(Deserialize, JsonSchema)]
struct DraftPage {
    draft_id: i64,
    after: Option<i32>,
}

#[derive(Deserialize, JsonSchema)]
struct Batch {
    draft_id: i64,
    idempotency_key: String,
    questions: Vec<QuestionInput>,
}

#[derive(Deserialize, JsonSchema)]
struct Text {
    text: String,
}

enum Scope {
    Read,
    Write,
    Submit,
}

#[tool_router]
impl AtlasTools {
    pub(super) fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Read Atlas Quizz single-choice question schema, import limits and the TXT template.")]
    async fn get_question_schema(&self, Extension(parts): Extension<Parts>) -> ToolResult {
        call(parts, Scope::Read, None, async |_| {
            let schema = schemars::schema_for!(QuestionInput);
            let limits = laravel::config()
                .section::<crate::config::imports::ImportLimits>()
                .safe();
            Ok(json!({
                "question_schema": schema,
                "options_required": ["A", "B", "C", "D"],
                "limits": limits,
                "txt_template": "Câu 1: Kết quả 2 + 2?\nA. 2\n*B. 4\nC. 3\nD. 5\nGiải thích: 2 + 2 = 4."
            }))
        })
        .await
    }

    #[tool(description = "Create a private exam draft owned by this MCP connection.")]
    async fn create_exam_draft(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<DraftInput>,
    ) -> ToolResult {
        call(parts, Scope::Write, None, async move |connection| {
            let id = drafts::create_mcp(&input.title, connection).await?;
            exams::save(
                id,
                exams::Settings {
                    title: input.title,
                    description: input.description,
                    duration_minutes: input.duration_minutes.unwrap_or(0),
                    feedback_mode: input.feedback_mode.unwrap_or_else(|| "instant".into()),
                    advance_seconds: input.advance_seconds.unwrap_or(3),
                    password: exams::PasswordChange::Keep,
                },
            )
            .await?;
            Ok(json!({ "draft_id": id, "status": "draft" }))
        })
        .await
    }

    #[tool(description = "Append an idempotent batch of validated questions to a private draft.")]
    async fn add_questions_batch(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<Batch>,
    ) -> ToolResult {
        call(parts, Scope::Write, Some(input.draft_id), async move |_| {
            let _permit = WRITE_WORKERS.try_acquire().map_err(|_| abort(429))?;
            let receipt = drafts::add_batch(input.draft_id, &input.idempotency_key, input.questions).await?;
            Ok(json!(receipt))
        })
        .await
    }

    #[tool(description = "Parse UTF-8 TXT and return line diagnostics, with no database write.")]
    async fn parse_txt_exam(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<Text>,
    ) -> ToolResult {
        call(parts, Scope::Read, None, async move |_| {
            Ok(json!(imports::preview_text(input.text).await?))
        })
        .await
    }

    #[tool(description = "Check the question count and missing explanations in an owned exam draft.")]
    async fn validate_exam_draft(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<DraftId>,
    ) -> ToolResult {
        let id = input.draft_id;
        call(parts, Scope::Read, Some(id), async move |_| {
            let version = exams::version(id).await?;
            let total = db::query!("SELECT count(*) FROM exam_questions WHERE exam_version_id = {id}")
                .scalar::<i64>()
                .await?
                .unwrap_or_default();
            let missing = db::query!(
                "SELECT count(*) FROM exam_questions eq JOIN question_versions q ON q.id = eq.question_version_id
                 WHERE eq.exam_version_id = {id} AND NULLIF(btrim(q.explanation), '') IS NULL"
            )
            .scalar::<i64>()
            .await?
            .unwrap_or_default();
            Ok(json!({
                "question_count": total,
                "missing_explanations": missing,
                "can_submit": version.status == "draft" && total > 0,
                "can_publish": total > 0 && (version.feedback_mode == "after_submit" || missing == 0),
            }))
        })
        .await
    }

    #[tool(description = "Submit an owned draft for the teacher to review.")]
    async fn submit_exam_draft(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<DraftId>,
    ) -> ToolResult {
        call(parts, Scope::Submit, Some(input.draft_id), async move |_| {
            drafts::submit(input.draft_id).await?;
            Ok(json!({ "status": "pending_review" }))
        })
        .await
    }

    #[tool(description = "Read an owned draft's status, moderation outcome and a page of question text.")]
    async fn get_exam_draft(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<DraftPage>,
    ) -> ToolResult {
        call(parts, Scope::Read, Some(input.draft_id), async move |_| {
            let version = exams::version(input.draft_id).await?;
            let mut items = exams::items(input.draft_id, input.after).await?;
            let more = items.len() > 20;
            items.truncate(20);
            let next = if more { items.last().map(|item| item.position) } else { None };
            Ok(json!({
                "draft_id": version.id, "status": version.status, "title": version.title, "description": version.description,
                "feedback_mode": version.feedback_mode, "advance_seconds": version.advance_seconds, "duration_minutes": version.duration_minutes,
                "rejection_reason": version.rejection_reason, "next": next, "questions": items
            }))
        }).await
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for AtlasTools {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions("Atlas Quizz accepts single-choice exam drafts. Only a teacher can publish.")
    }
}

async fn call(
    parts: Parts,
    scope: Scope,
    draft: Option<i64>,
    execute: impl AsyncFnOnce(i64) -> laravel::Result<Value> + Send,
) -> ToolResult {
    let session = parts
        .extensions
        .get::<ToolSession>()
        .cloned()
        .ok_or_else(|| ErrorData::invalid_request("Missing Atlas Quizz connection", None))?;
    let permitted = match scope {
        Scope::Read => true,
        Scope::Write => session.access.allow_write,
        Scope::Submit => session.access.allow_submit,
    };
    if !permitted {
        return Ok(CallToolResult::structured_error(
            json!({ "status": 403, "message": "Insufficient scope" }),
        ));
    }
    let id = session.access.id;
    let result = session
        .context
        .scope(async move {
            db::transaction(async |_| {
                connections::lock_active(id).await?;
                if let Some(draft) = draft {
                    connections::owns(draft, id).await?;
                }
                execute(id).await
            })
            .await
        })
        .await;
    Ok(match result {
        Ok(value) => CallToolResult::structured(value),
        Err(error) => {
            let status = error.status().as_u16();
            let message = match status {
                401 => "Connection expired or revoked",
                404 => "Draft not found",
                409 => "Draft status or batch key conflicts with the request",
                413 => "Content exceeds the configured size",
                422 => "Invalid exam or question data",
                429 => "Try again later",
                _ => "Atlas Quizz could not process the request",
            };
            CallToolResult::structured_error(json!({ "status": status, "message": message }))
        }
    })
}
