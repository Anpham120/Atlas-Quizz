export interface ExamVersion {
    id: number;
    exam_id: number;
    version_no: number;
    title: string;
    description: string | null;
    duration_minutes: number;
    feedback_mode: 'instant' | 'after_submit';
    advance_seconds: number;
    has_password: boolean;
    status: 'draft' | 'pending_review' | 'published' | 'rejected';
    rejection_reason: string | null;
    public_code: string | null;
    is_open: boolean;
    is_current: boolean;
}

export const statusLabels = {
    draft: 'Nháp',
    pending_review: 'Chờ duyệt',
    published: 'Đã xuất bản',
    rejected: 'Từ chối',
} as const;
