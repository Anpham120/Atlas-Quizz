export const keys = ['A', 'B', 'C', 'D'] as const;
export type Key = (typeof keys)[number];

export interface QuestionInput {
    type: 'single_choice';
    content: string;
    options: { key: Key; content: string }[];
    correct_option: Key;
    explanation: string | null;
}
