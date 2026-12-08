import { Head, Link } from '@inertiajs/react';
import { lazy, Suspense, useCallback, useRef, useState } from 'react';
import { Button } from '../../components/ui/button';
import { type QuestionInput } from '../../features/questions/types';
import TeacherLayout from '../../layouts/teacher-layout';
import { teacherApi } from '../../lib/teacher-api';

const CodeEditor = lazy(() => import('../../features/questions/code-editor'));
const QuestionPreview = lazy(() => import('../../features/questions/question-preview'));
const example = 'Câu 1: Kết quả của 2 + 2 là bao nhiêu?\nA. 3\n*B. 4\nC. 5\nD. 6\nGiải thích: Cộng hai số 2.';
const pageSize = 10;

interface Diagnostic {
    line: number;
    field: string;
    reason: string;
    question_number: number | null;
}

interface Preview {
    total: number;
    questions: { line: number; question_number: number; question: QuestionInput }[];
    errors: Diagnostic[];
    warnings: Diagnostic[];
}

interface Limits {
    batch_questions: number;
    batch_bytes: number;
    text_bytes: number;
}

function makeBatches(questions: QuestionInput[], limits: Limits): QuestionInput[][] {
    const encoder = new TextEncoder();
    const batches: QuestionInput[][] = [];
    let batch: QuestionInput[] = [];
    let bytes = 2;
    for (const question of questions) {
        const size = encoder.encode(JSON.stringify(question)).length + 1;
        if (size > limits.batch_bytes) throw new Error('Một câu vượt quá giới hạn dung lượng của lô.');
        if (batch.length === limits.batch_questions || bytes + size > limits.batch_bytes) {
            batches.push(batch);
            batch = [];
            bytes = 2;
        }
        batch.push(question);
        bytes += size;
    }
    if (batch.length) batches.push(batch);
    return batches;
}

export default function ImportPage({ limits }: { limits: Limits }) {
    const [text, setText] = useState('');
    const [editorInitial, setEditorInitial] = useState('');
    const [codeEditor, setCodeEditor] = useState(false);
    const [tab, setTab] = useState<'edit' | 'preview'>('edit');
    const [title, setTitle] = useState('');
    const [preview, setPreview] = useState<Preview | null>(null);
    const [page, setPage] = useState(0);
    const [filter, setFilter] = useState('');
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState('');
    const [draftId, setDraftId] = useState<number | null>(null);
    const [submitted, setSubmitted] = useState(false);
    const attempt = useRef<{ id: number; key: string } | null>(null);
    const textarea = useRef<HTMLTextAreaElement>(null);
    const jump = useRef<((line: number) => void) | null>(null);

    const changeText = useCallback((value: string) => {
        setText(value);
        setPreview(null);
        setDraftId(null);
        setSubmitted(false);
        attempt.current = null;
    }, []);
    const onEditorReady = useCallback((go: (line: number) => void) => {
        jump.current = go;
    }, []);

    async function run(action: () => Promise<void>) {
        setError('');
        setBusy(true);
        try {
            await action();
        } catch (cause) {
            setError(cause instanceof Error ? cause.message : 'Yêu cầu thất bại.');
        } finally {
            setBusy(false);
        }
    }

    async function loadText(file: File) {
        if (file.size > limits.text_bytes)
            throw new Error(`Tệp TXT vượt quá ${limits.text_bytes.toLocaleString('vi-VN')} byte.`);
        const contents = new TextDecoder('utf-8', { fatal: true }).decode(await file.arrayBuffer());
        setCodeEditor(false);
        changeText(contents);
    }

    function moveTo(line: number) {
        setTab('edit');
        requestAnimationFrame(() => {
            if (codeEditor) {
                jump.current?.(line);
                return;
            }
            const offset = text
                .split('\n')
                .slice(0, line - 1)
                .reduce((sum, value) => sum + value.length + 1, 0);
            textarea.current?.focus();
            textarea.current?.setSelectionRange(offset, offset);
        });
    }

    async function save() {
        if (!preview || preview.errors.length) return;
        const batches = makeBatches(
            preview.questions.map(({ question }) => question),
            limits,
        );
        if (!attempt.current) {
            const draft = await teacherApi<{ id: number }>('drafts', 'POST', { title, source: 'txt' });
            attempt.current = { id: draft.id, key: crypto.randomUUID() };
        }
        const { id, key } = attempt.current;
        for (const [index, questions] of batches.entries()) {
            await teacherApi(`drafts/${id}/batches`, 'POST', { idempotency_key: `${key}-${index}`, questions });
        }
        setDraftId(id);
    }

    const diagnostics = [...(preview?.errors ?? []), ...(preview?.warnings ?? [])].filter((item) =>
        `Dòng ${item.line} ${item.field} ${item.reason}`.toLowerCase().includes(filter.toLowerCase()),
    );

    return (
        <TeacherLayout active="/admin/import">
            <Head title="Nhập TXT · Atlas Quizz" />
            <h1 className="mb-5 text-3xl font-bold">Nhập câu hỏi từ TXT</h1>
            <div className="mb-4 flex gap-2 lg:hidden">
                <Button variant={tab === 'edit' ? 'primary' : 'outline'} onClick={() => setTab('edit')}>
                    Soạn thảo
                </Button>
                <Button variant={tab === 'preview' ? 'primary' : 'outline'} onClick={() => setTab('preview')}>
                    Xem trước
                </Button>
            </div>
            {error && (
                <p role="alert" className="mb-4 text-atlas-error">
                    {error}
                </p>
            )}
            <div className="grid gap-5 lg:grid-cols-2">
                <section className={`min-w-0 space-y-4 ${tab === 'edit' ? '' : 'hidden lg:block'}`}>
                    <label className="block font-semibold">
                        Tiêu đề đề thi
                        <input
                            className="mt-1 w-full rounded-lg border-2 bg-white p-2"
                            maxLength={160}
                            value={title}
                            disabled={busy || attempt.current !== null}
                            onChange={(event) => setTitle(event.target.value)}
                        />
                    </label>
                    <div className="flex flex-wrap gap-2">
                        <label className="block">
                            Mở tệp TXT
                            <input
                                type="file"
                                accept=".txt,text/plain"
                                className="block max-w-full"
                                disabled={busy}
                                onChange={(event) => {
                                    const file = event.target.files?.[0];
                                    if (file) void run(() => loadText(file));
                                    event.target.value = '';
                                }}
                            />
                        </label>
                        <Button
                            variant="outline"
                            disabled={busy}
                            onClick={() => {
                                setCodeEditor(false);
                                changeText(example);
                            }}
                        >
                            Dùng mẫu
                        </Button>
                        <Button
                            variant="outline"
                            disabled={busy}
                            onClick={() => {
                                setEditorInitial(text);
                                setCodeEditor(!codeEditor);
                            }}
                        >
                            {codeEditor ? 'Dùng ô văn bản' : 'Dùng CodeMirror'}
                        </Button>
                    </div>
                    <p>
                        Dùng mẫu <code>Câu 1:</code>, bốn lựa chọn A–D và dấu <code>*</code> trước đáp án đúng.
                    </p>
                    <fieldset disabled={busy} className="min-w-0">
                        {codeEditor && !busy ? (
                            <Suspense fallback={<p>Đang tải trình soạn thảo…</p>}>
                                <CodeEditor initial={editorInitial} onChange={changeText} onReady={onEditorReady} />
                            </Suspense>
                        ) : (
                            <textarea
                                ref={textarea}
                                aria-label="Nội dung TXT"
                                className="min-h-64 w-full rounded-lg border-2 bg-white p-3 font-mono"
                                value={text}
                                onChange={(event) => changeText(event.target.value)}
                            />
                        )}
                    </fieldset>
                    <Button
                        disabled={busy || !text.trim()}
                        onClick={() =>
                            void run(async () => {
                                setPreview(await teacherApi<Preview>('import/parse', 'POST', { text }));
                                setPage(0);
                                setTab('preview');
                            }).finally(() => setEditorInitial(text))
                        }
                    >
                        Phân tích và xem trước
                    </Button>
                </section>
                <section className={`min-w-0 space-y-3 ${tab === 'preview' ? '' : 'hidden lg:block'}`}>
                    {preview ? (
                        <>
                            <p aria-live="polite">
                                {preview.questions.length}/{preview.total} câu hợp lệ · {preview.errors.length} lỗi ·{' '}
                                {preview.warnings.length} cảnh báo
                            </p>
                            {(preview.errors.length > 0 || preview.warnings.length > 0) && (
                                <>
                                    <input
                                        aria-label="Tìm lỗi hoặc cảnh báo"
                                        className="w-full rounded-lg border-2 bg-white p-2"
                                        value={filter}
                                        onChange={(event) => setFilter(event.target.value)}
                                    />
                                    <ul className="max-h-52 overflow-y-auto">
                                        {diagnostics.map((item, index) => (
                                            <li key={index}>
                                                <button
                                                    className="min-h-11 text-left underline"
                                                    onClick={() => moveTo(item.line)}
                                                >
                                                    Dòng {item.line} · {item.field} · {item.reason}
                                                </button>
                                            </li>
                                        ))}
                                    </ul>
                                </>
                            )}
                            <div className="flex flex-wrap items-center gap-3">
                                <Button
                                    disabled={
                                        busy ||
                                        !title.trim() ||
                                        !!preview.errors.length ||
                                        !preview.questions.length ||
                                        submitted
                                    }
                                    onClick={() => void run(save).finally(() => setEditorInitial(text))}
                                >
                                    Lưu nháp
                                </Button>
                                {draftId && !submitted && (
                                    <Button
                                        variant="outline"
                                        disabled={busy}
                                        onClick={() =>
                                            void run(async () => {
                                                await teacherApi(`drafts/${draftId}/submit`, 'POST');
                                                setSubmitted(true);
                                            }).finally(() => setEditorInitial(text))
                                        }
                                    >
                                        Gửi duyệt
                                    </Button>
                                )}
                                {submitted ? (
                                    <Link href="/admin/review" className="underline">
                                        Đã gửi · Mở hàng chờ duyệt
                                    </Link>
                                ) : (
                                    draftId && <p role="status">Đã lưu nháp #{draftId}</p>
                                )}
                            </div>
                            <Suspense fallback={<p>Đang tải xem trước…</p>}>
                                {preview.questions
                                    .slice(page * pageSize, (page + 1) * pageSize)
                                    .map(({ line, question_number, question }) => (
                                        <div key={line}>
                                            <p className="mb-1 font-semibold">Câu {question_number}</p>
                                            <QuestionPreview question={question} />
                                        </div>
                                    ))}
                            </Suspense>
                            {preview.questions.length > pageSize && (
                                <div className="flex gap-2">
                                    <Button variant="outline" disabled={page === 0} onClick={() => setPage(page - 1)}>
                                        Trước
                                    </Button>
                                    <Button
                                        variant="outline"
                                        disabled={(page + 1) * pageSize >= preview.questions.length}
                                        onClick={() => setPage(page + 1)}
                                    >
                                        Sau
                                    </Button>
                                </div>
                            )}
                        </>
                    ) : (
                        <p>Phân tích văn bản để xem các câu hỏi và lỗi định dạng.</p>
                    )}
                </section>
            </div>
        </TeacherLayout>
    );
}
