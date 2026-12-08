use laravel::{prelude::Enum, validation::Validate};
mod txt;

pub use txt::{Diagnostic, Preview, parse};

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, Debug, Deserialize, Enum, Eq, PartialEq, Serialize, schemars::JsonSchema)]
pub enum Key {
    A,
    B,
    C,
    D,
}

impl Key {
    pub const ALL: [Self; 4] = [Self::A, Self::B, Self::C, Self::D];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn label(self) -> &'static str {
        ["A", "B", "C", "D"][self.index()]
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Enum, Eq, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QuestionType {
    SingleChoice,
}

#[derive(Debug, Deserialize, Serialize, Validate, schemars::JsonSchema)]
pub struct QuestionInput {
    #[serde(rename = "type")]
    pub kind: QuestionType,
    pub content: String,
    pub options: Vec<OptionInput>,
    pub correct_option: Key,
    pub explanation: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Validate, schemars::JsonSchema)]
pub struct OptionInput {
    pub key: Key,
    pub content: String,
}

impl QuestionInput {
    pub fn normalize(&mut self) {
        self.content = normalize_text(&self.content);
        for option in &mut self.options {
            option.content = normalize_text(&option.content);
        }
        self.options.sort_by_key(|option| option.key.index());
        self.explanation = self
            .explanation
            .take()
            .map(|text| normalize_text(&text))
            .filter(|text| !text.is_empty());
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        if self.content.trim().is_empty() || self.content.contains('\0') {
            return Err("Nội dung câu hỏi rỗng hoặc chứa ký tự không hợp lệ.");
        }
        if self.options.len() != Key::ALL.len()
            || Key::ALL
                .iter()
                .any(|key| self.options.iter().filter(|option| option.key == *key).count() != 1)
        {
            return Err("Mỗi câu phải có đủ bốn lựa chọn A–D, mỗi chữ xuất hiện một lần.");
        }
        if self
            .options
            .iter()
            .any(|option| option.content.trim().is_empty() || option.content.contains('\0'))
        {
            return Err("Lựa chọn rỗng hoặc chứa ký tự không hợp lệ.");
        }
        if self.explanation.as_ref().is_some_and(|text| text.contains('\0')) {
            return Err("Giải thích chứa ký tự không hợp lệ.");
        }
        Ok(())
    }
}

fn normalize_text(text: &str) -> String {
    text.trim().nfc().collect()
}

static PREVIEW_WORKERS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);

pub async fn preview_text(text: String) -> laravel::Result<Preview> {
    let limits = laravel::config()
        .section::<crate::config::imports::ImportLimits>()
        .safe();
    if text.len() > limits.text_bytes() {
        return Err(laravel::abort(413));
    }
    let permit = PREVIEW_WORKERS.try_acquire().map_err(|_| laravel::abort(429))?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        parse(&text)
    })
    .await
    .map_err(|_| laravel::abort(500))
}
