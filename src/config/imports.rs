use laravel::config::Section;
use serde::Serialize;

#[derive(Clone, Section, Serialize)]
pub struct ImportLimits {
    #[env("ATLAS_IMPORT_BATCH_QUESTIONS", default = 50)]
    batch_questions: usize,
    #[env("ATLAS_IMPORT_BATCH_BYTES", default = 524288)]
    batch_bytes: usize,
    #[env("ATLAS_IMPORT_TEXT_BYTES", default = 1048576)]
    text_bytes: usize,
}

impl ImportLimits {
    pub fn safe(&self) -> Self {
        Self {
            batch_questions: self.batch_questions.clamp(1, 200),
            batch_bytes: self.batch_bytes.clamp(1024, 768 * 1024),
            text_bytes: self.text_bytes.clamp(1024, 1024 * 1024),
        }
    }

    pub fn batch_questions(&self) -> usize {
        self.batch_questions
    }

    pub fn batch_bytes(&self) -> usize {
        self.batch_bytes
    }

    pub fn text_bytes(&self) -> usize {
        self.text_bytes
    }
}
