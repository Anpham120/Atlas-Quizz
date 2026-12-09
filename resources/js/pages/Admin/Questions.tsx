import { Head, Link, router } from '@inertiajs/react';
import { lazy, Suspense, useState } from 'react';
import { Button, buttonVariants } from '../../components/ui/button';
import { keys, type Key, type QuestionInput } from '../../features/questions/types';
import TeacherLayout from '../../layouts/teacher-layout';
import { teacherApi } from '../../lib/teacher-api';

const QuestionPreview = lazy(() => import('../../features/questions/question-preview'));
const field = 'mt-1 min-h-11 w-full rounded-lg border-2 bg-white p-2';

interface Entry {
    id: number;
    version_id: number;
    version_no: number;
    content: string;
    explanation: string | null;
}

interface Props {
    bank: { entries: Entry[]; next: number | null };
    search: string;
}

interface StoredOption {
    position: number;
    content: string;
    is_correct: boolean;
}

function emptyQuestion(): QuestionInput {
    return {
        type: 'single_choice',
        content: '',
        options: keys.map((key) => ({ key, content: '' })),
        correct_option: 'A',
        explanation: null,
    };
}

export default function Questions({ bank, search }: Props) {
    const [filter, setFilter] = useState(search);
    const [edit, setEdit] = useState<{ entry: Entry | null; question: QuestionInput } | null>(null);
    const [preview, setPreview] = useState<QuestionInput | null>(null);
    const [selection, setSelection] = useState<number[]>([]);
    const [draftTitle, setDraftTitle] = useState('');
    const [draftId, setDraftId] = useState<number | null>(null);
    const [submitted, setSubmitted] = useState(false);
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState('');

    async function run(action: () => Promise<void>) {
        setBusy(true);
        setError('');
        try {
            await action();
        } catch (cause) {
            setError(cause instanceof Error ? cause.message : 'Yêu cầu thất bại.');
        } finally {
            setBusy(false);
        }
    }

    async function read(entry: Entry): Promise<QuestionInput> {
        const options = await teacherApi<StoredOption[]>(`question-versions/${entry.version_id}/options`);
        const correct = options.find((option) => option.is_correct);
        if (options.length !== keys.length || !correct) throw new Error('Phiên bản câu hỏi chưa đầy đủ.');
        return {
            ...emptyQuestion(),
            content: entry.content,
            explanation: entry.explanation,
            options: options.map((option) => ({ key: keys[option.position - 1], content: option.content })),
            correct_option: keys[correct.position - 1],
        };
    }

    function editQuestion(question: QuestionInput) {
        if (edit) setEdit({ ...edit, question });
    }

    async function save() {
        if (!edit) return;
        const { entry, question } = edit;
        await teacherApi(entry ? `questions/${entry.id}` : 'questions', entry ? 'PATCH' : 'POST', {
            question,
            expected_version_id: entry?.version_id,
        });
        setEdit(null);
        setPreview(null);
        router.reload();
    }

    async function createDraft() {
        let id = draftId;
        if (id === null) {
            const draft = await teacherApi<{ id: number }>('drafts', 'POST', { title: draftTitle, source: 'manual' });
            id = draft.id;
            setDraftId(id);
        }
        for (const version of selection) {
            await teacherApi(`drafts/${id}/questions`, 'POST', { version_id: version });
            setSelection((current) => current.filter((value) => value !== version));
        }
    }

    return (
        <TeacherLayout active="/admin/questions">
            <Head title="Ngân hàng câu hỏi · Atlas Quizz" />
            <h1 className="mb-5 text-3xl font-bold">Ngân hàng câu hỏi</h1>
            {error && (
                <p role="alert" className="mb-4 text-atlas-error">
                    {error}
                </p>
            )}
            <div className="mb-4 flex flex-wrap items-end gap-3">
                <label className="min-w-56 flex-1 font-semibold">
                    Tìm câu hỏi
                    <input
                        value={filter}
                        onChange={(event) => setFilter(event.target.value)}
                        maxLength={120}
                        className={field}
                        onKeyDown={(event) => {
                            if (event.key === 'Enter') router.get('/admin/questions', { search: filter });
                        }}
                    />
                </label>
                <Button variant="outline" onClick={() => router.get('/admin/questions', { search: filter })}>
                    Tìm
                </Button>
                <Button
                    disabled={busy}
                    onClick={() => {
                        setPreview(null);
                        setEdit({ entry: null, question: emptyQuestion() });
                    }}
                >
                    Tạo câu hỏi
                </Button>
            </div>
            {edit && (
                <section aria-label="Biên tập câu hỏi" className="mb-5 grid gap-3 rounded-xl border-2 bg-white p-4">
                    <h2 className="text-xl font-semibold">{edit.entry ? 'Tạo phiên bản mới' : 'Tạo câu hỏi'}</h2>
                    <div>
                        <label htmlFor="question-content">Nội dung</label>
                        <textarea
                            id="question-content"
                            className={field}
                            value={edit.question.content}
                            onChange={(event) => editQuestion({ ...edit.question, content: event.target.value })}
                        />
                    </div>
                    <div className="grid gap-3 sm:grid-cols-2">
                        {edit.question.options.map(({ key, content }) => (
                            <label key={key}>
                                Lựa chọn {key}
                                <textarea
                                    className={field}
                                    value={content}
                                    onChange={(event) =>
                                        editQuestion({
                                            ...edit.question,
                                            options: edit.question.options.map((option) =>
                                                option.key === key ? { key, content: event.target.value } : option,
                                            ),
                                        })
                                    }
                                />
                            </label>
                        ))}
                    </div>
                    <label>
                        Đáp án đúng
                        <select
                            className={field}
                            value={edit.question.correct_option}
                            onChange={(event) =>
                                editQuestion({ ...edit.question, correct_option: event.target.value as Key })
                            }
                        >
                            {keys.map((key) => (
                                <option key={key}>{key}</option>
                            ))}
                        </select>
                    </label>
                    <label>
                        Giải thích
                        <textarea
                            className={field}
                            value={edit.question.explanation ?? ''}
                            onChange={(event) =>
                                editQuestion({ ...edit.question, explanation: event.target.value || null })
                            }
                        />
                    </label>
                    <div className="flex flex-wrap gap-2">
                        <Button disabled={busy} onClick={() => void run(save)}>
                            Lưu câu hỏi
                        </Button>
                        <Button variant="outline" disabled={busy} onClick={() => setPreview(edit.question)}>
                            Xem trước bản sửa
                        </Button>
                        <Button
                            variant="outline"
                            disabled={busy}
                            onClick={() => {
                                setEdit(null);
                                setPreview(null);
                            }}
                        >
                            Hủy
                        </Button>
                    </div>
                </section>
            )}
            {preview && (
                <section className="mb-5">
                    <h2 className="mb-2 text-xl font-semibold">Xem trước</h2>
                    <Suspense fallback={<p>Đang tải xem trước…</p>}>
                        <QuestionPreview question={preview} />
                    </Suspense>
                    <Button variant="outline" className="mt-2" onClick={() => setPreview(null)}>
                        Đóng xem trước
                    </Button>
                </section>
            )}
            <section className="mb-5 rounded-xl border-2 bg-white p-4" aria-label="Tạo đề từ câu đã chọn">
                <div className="flex flex-wrap items-end gap-3">
                    <label className="min-w-56 flex-1">
                        Tiêu đề đề thi
                        <input
                            className={field}
                            maxLength={160}
                            value={draftTitle}
                            disabled={draftId !== null || busy}
                            onChange={(event) => setDraftTitle(event.target.value)}
                        />
                    </label>
                    <Button
                        disabled={busy || submitted || !draftTitle.trim() || !selection.length}
                        onClick={() => void run(createDraft)}
                    >
                        {draftId ? 'Thêm vào bản nháp' : 'Tạo bản nháp'} · {selection.length} câu
                    </Button>
                    {draftId && !submitted && (
                        <Button
                            variant="outline"
                            disabled={busy}
                            onClick={() =>
                                void run(async () => {
                                    await teacherApi(`drafts/${draftId}/submit`, 'POST');
                                    setSubmitted(true);
                                })
                            }
                        >
                            Gửi duyệt
                        </Button>
                    )}
                    {submitted && (
                        <Link href="/admin/review" className="underline">
                            Đã gửi · Mở hàng chờ duyệt
                        </Link>
                    )}
                </div>
            </section>
            {bank.entries.length === 0 ? (
                <p>Không tìm thấy câu hỏi.</p>
            ) : (
                <ul className="grid gap-3">
                    {bank.entries.map((entry) => (
                        <li
                            key={entry.id}
                            className="flex flex-wrap items-center justify-between gap-3 rounded-lg border-2 bg-white p-3"
                        >
                            <label className="flex min-w-0 flex-1 items-start gap-2">
                                <input
                                    type="checkbox"
                                    className="mt-1"
                                    checked={selection.includes(entry.version_id)}
                                    disabled={busy || submitted}
                                    onChange={(event) =>
                                        setSelection(
                                            event.target.checked
                                                ? [...selection, entry.version_id]
                                                : selection.filter((id) => id !== entry.version_id),
                                        )
                                    }
                                />
                                <span className="min-w-0 wrap-anywhere">
                                    {entry.content} <span className="text-sm">· v{entry.version_no}</span>
                                </span>
                            </label>
                            <div className="flex flex-wrap gap-2">
                                <Button
                                    variant="outline"
                                    disabled={busy}
                                    onClick={() => void run(async () => setPreview(await read(entry)))}
                                >
                                    Xem
                                </Button>
                                <Button
                                    variant="outline"
                                    disabled={busy}
                                    onClick={() =>
                                        void run(async () => {
                                            setPreview(null);
                                            setEdit({ entry, question: await read(entry) });
                                        })
                                    }
                                >
                                    Sửa
                                </Button>
                                <Button
                                    variant="outline"
                                    disabled={busy}
                                    onClick={() =>
                                        void run(async () => {
                                            if (!window.confirm('Lưu trữ câu hỏi này?')) return;
                                            await teacherApi(`questions/${entry.id}`, 'DELETE');
                                            setSelection((current) => current.filter((id) => id !== entry.version_id));
                                            router.reload();
                                        })
                                    }
                                >
                                    Lưu trữ
                                </Button>
                            </div>
                        </li>
                    ))}
                </ul>
            )}
            {bank.next !== null && (
                <Link
                    preserveState
                    href={`/admin/questions?${new URLSearchParams({ search, before: String(bank.next) })}`}
                    className={`${buttonVariants({ variant: 'outline' })} mt-4`}
                >
                    Trang sau
                </Link>
            )}
        </TeacherLayout>
    );
}
