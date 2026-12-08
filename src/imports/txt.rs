use std::collections::HashSet;

use serde::Serialize;
use unicode_normalization::UnicodeNormalization;

use super::{Key, OptionInput, QuestionInput, QuestionType};

#[derive(Debug, Serialize)]
pub struct Diagnostic {
    pub line: usize,
    pub question_number: Option<u32>,
    pub field: String,
    pub reason: &'static str,
}

#[derive(Default, Serialize)]
pub struct Preview {
    pub total: usize,
    pub questions: Vec<ParsedQuestion>,
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
}

#[derive(Serialize)]
pub struct ParsedQuestion {
    pub line: usize,
    pub question_number: u32,
    pub question: QuestionInput,
}

enum Field {
    Content,
    Option(usize),
    Explanation,
}

struct Draft {
    line: usize,
    number: Option<u32>,
    content: String,
    options: Vec<(usize, bool, OptionInput)>,
    explanation: Option<String>,
    errors: Vec<Diagnostic>,
    field: Field,
}

impl Draft {
    fn issue(&self, line: usize, field: impl Into<String>, reason: &'static str) -> Diagnostic {
        Diagnostic {
            line,
            question_number: self.number,
            field: field.into(),
            reason,
        }
    }

    fn append(&mut self, line: &str) {
        let target = match self.field {
            Field::Content => &mut self.content,
            Field::Option(index) => &mut self.options[index].2.content,
            Field::Explanation => self.explanation.get_or_insert_default(),
        };
        if !target.is_empty() {
            target.push('\n');
        }
        target.push_str(line);
    }

    fn finish(mut self, result: &mut Preview, seen: &mut HashSet<String>) {
        result.total += 1;
        for key in Key::ALL {
            if !self.options.iter().any(|(_, _, option)| option.key == key) {
                self.errors.push(self.issue(self.line, key.label(), "Thiếu lựa chọn."));
            }
        }
        let marked: Vec<_> = self.options.iter().filter(|(_, correct, _)| *correct).collect();
        if marked.len() != 1 {
            self.errors.push(self.issue(
                marked.get(1).map_or(self.line, |(line, _, _)| *line),
                "correct_option",
                "Dùng dấu * trước đúng một lựa chọn.",
            ));
        }
        for (line, _, option) in &self.options {
            if option.content.trim().is_empty() {
                self.errors
                    .push(self.issue(*line, option.key.label(), "Lựa chọn rỗng."));
            }
        }
        if self.content.trim().is_empty() {
            self.errors
                .push(self.issue(self.line, "content", "Nội dung câu hỏi rỗng."));
        }
        if !self.errors.is_empty() {
            result.errors.extend(self.errors);
            return;
        }

        let mut question = QuestionInput {
            kind: QuestionType::SingleChoice,
            content: std::mem::take(&mut self.content),
            correct_option: marked[0].2.key,
            options: std::mem::take(&mut self.options)
                .into_iter()
                .map(|(_, _, option)| option)
                .collect(),
            explanation: self.explanation.take(),
        };
        question.normalize();
        if let Err(reason) = question.validate() {
            result.errors.push(self.issue(self.line, "question", reason));
            return;
        }
        let fingerprint = question
            .content
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        if !seen.insert(fingerprint) {
            result
                .warnings
                .push(self.issue(self.line, "content", "Nội dung câu hỏi trùng với câu trước."));
        }
        result.questions.push(ParsedQuestion {
            line: self.line,
            question_number: self.number.expect("A valid question has a number"),
            question,
        });
    }
}

enum Block {
    Code(char, usize),
    Math(&'static str),
}

impl Block {
    fn opening(line: &str) -> Option<Self> {
        if let Some(marker) = line.chars().next().filter(|c| matches!(c, '`' | '~')) {
            let width = line.chars().take_while(|&c| c == marker).count();
            if width >= 3 && (marker != '`' || !line[width..].contains('`')) {
                return Some(Self::Code(marker, width));
            }
        }
        match line {
            "$$" => Some(Self::Math("$$")),
            "\\[" => Some(Self::Math("\\]")),
            _ => None,
        }
    }

    fn closes(&self, line: &str) -> bool {
        match *self {
            Self::Code(marker, width) => line.len() >= width && line.chars().all(|c| c == marker),
            Self::Math(marker) => line == marker,
        }
    }
}

pub fn parse(source: &str) -> Preview {
    let mut preview = Preview::default();
    let mut seen = HashSet::new();
    let mut draft: Option<Draft> = None;
    let mut block = None::<(Block, usize)>;

    for (index, line) in source.trim_start_matches('\u{feff}').lines().enumerate() {
        let number = index + 1;
        let normalized: String = line.trim().nfc().collect();
        let trimmed = normalized.as_str();
        if let Some((active, _)) = &block {
            if active.closes(trimmed) {
                block = None;
            }
            if let Some(question) = draft.as_mut() {
                question.append(line);
            }
            continue;
        }
        if let Some((label, content)) = header(trimmed) {
            if let Some(current) = draft.take() {
                current.finish(&mut preview, &mut seen);
            }
            let mut current = Draft {
                line: number,
                number: label,
                content: content.to_owned(),
                options: Vec::new(),
                explanation: None,
                errors: Vec::new(),
                field: Field::Content,
            };
            if label.is_none() {
                current
                    .errors
                    .push(current.issue(number, "header", "Dùng tiêu đề Câu <số>:"));
            }
            draft = Some(current);
            continue;
        }

        let Some(question) = draft.as_mut() else {
            if !trimmed.is_empty() {
                preview.errors.push(Diagnostic {
                    line: number,
                    question_number: None,
                    field: "header".into(),
                    reason: "Nội dung phải bắt đầu bằng Câu <số>:",
                });
            }
            continue;
        };
        if let Some(opening) = Block::opening(trimmed) {
            block = Some((opening, number));
            question.append(line);
        } else if let Some((key, correct, content)) = option(trimmed) {
            if question.options.iter().any(|(_, _, item)| item.key == key) {
                question
                    .errors
                    .push(question.issue(number, key.label(), "Lựa chọn bị trùng."));
            }
            question.field = Field::Option(question.options.len());
            question.options.push((
                number,
                correct,
                OptionInput {
                    key,
                    content: content.into(),
                },
            ));
        } else if let Some(content) = trimmed.strip_prefix("Giải thích:") {
            if question.explanation.is_some() {
                question
                    .errors
                    .push(question.issue(number, "explanation", "Giải thích bị trùng."));
            }
            question.explanation = Some(content.trim_start().into());
            question.field = Field::Explanation;
        } else {
            question.append(line);
        }
    }
    if let Some(mut last) = draft {
        if let Some((_, line)) = block {
            last.errors
                .push(last.issue(line, "content", "Khối Markdown chưa được đóng."));
        }
        last.finish(&mut preview, &mut seen);
    }
    if preview.total == 0 && preview.errors.is_empty() {
        preview.errors.push(Diagnostic {
            line: 1,
            question_number: None,
            field: "header".into(),
            reason: "Chưa có câu hỏi.",
        });
    }
    preview
}

fn header(line: &str) -> Option<(Option<u32>, &str)> {
    let (prefix, rest) = line.split_once(char::is_whitespace)?;
    if !matches!(prefix, "Câu" | "Question") {
        return None;
    }
    let rest = rest.trim_start();
    let Some((label, content)) = rest.split_once([':', '.']) else {
        return rest.starts_with(|c: char| c.is_ascii_digit()).then_some((None, rest));
    };
    let label = label.trim();
    if !label.chars().next().is_some_and(|c| c.is_ascii_digit()) && label.contains(char::is_whitespace) {
        return None;
    }
    Some((
        label.parse::<u32>().ok().filter(|number| *number > 0),
        content.trim_start(),
    ))
}

fn option(line: &str) -> Option<(Key, bool, &str)> {
    let (marker, content) = if let Some(rest) = line.strip_prefix('*') {
        (true, rest.trim_start())
    } else {
        (false, line)
    };
    let (label, text) = content.split_once(['.', ')'])?;
    let key = Key::ALL.into_iter().find(|key| key.label() == label)?;
    Some((key, marker, text.trim_start()))
}
