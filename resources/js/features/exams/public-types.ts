export interface PublicExam {
    id: number;
    code: string;
    title: string;
    description: string | null;
    duration_minutes: number;
    requires_password: boolean;
    feedback_mode: 'instant' | 'after_submit';
    is_open: boolean;
    question_count: number;
}

export interface AttemptStatus {
    id: number;
    title: string;
    status: 'in_progress' | 'submitted' | 'expired';
    feedback_mode: PublicExam['feedback_mode'];
    advance_seconds: number;
    server_now: number;
    started_at: number;
    answered_count: number;
    expires_at: number | null;
}
