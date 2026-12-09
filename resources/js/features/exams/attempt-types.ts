export interface Answer {
    selected_option_id: number | null;
    revision: number;
    confirmed: boolean;
}

export interface Feedback {
    is_correct: boolean;
    correct_option_id: number;
    explanation: string | null;
}

export interface ExamItem extends Answer {
    id: number;
    position: number;
    content: string;
    options: { id: number; position: number; content: string }[];
    feedback: Feedback | null;
}

export interface Chunk {
    entries: ExamItem[];
    next: number | null;
    total: number;
}

export interface PendingAnswer {
    attempt: number;
    question: number;
    revision: number;
    selected_option_id: number | null;
    confirm: boolean;
}

export interface Summary {
    attempt_id: number;
    correct_count: number;
    incorrect_count: number;
    unanswered_count: number;
    total_questions: number;
    score: string;
    elapsed_seconds: number;
    status: string;
}
