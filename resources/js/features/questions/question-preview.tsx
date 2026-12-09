import Markdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import remarkMath from 'remark-math';
import rehypeKatex from 'rehype-katex';
import 'katex/dist/katex.min.css';
import { type QuestionInput } from './types';

export function Content({ text }: { text: string }) {
    return (
        <div className="min-w-0 wrap-anywhere [&_pre]:overflow-x-auto [&_pre]:rounded-lg [&_pre]:bg-atlas-bg [&_pre]:p-3 [&_.katex-display]:overflow-x-auto [&_table]:block [&_table]:overflow-x-auto [&_a]:underline">
            <Markdown
                skipHtml
                disallowedElements={['img', 'iframe', 'script', 'input']}
                remarkPlugins={[remarkGfm, remarkMath]}
                rehypePlugins={[[rehypeKatex, { trust: false, maxExpand: 500, maxSize: 20 }]]}
            >
                {text}
            </Markdown>
        </div>
    );
}

export default function QuestionPreview({ question }: { question: QuestionInput }) {
    return (
        <article className="min-w-0 space-y-3 rounded-xl border-2 bg-white p-4">
            <Content text={question.content} />
            <ul className="space-y-2">
                {question.options.map(({ key, content }) => (
                    <li
                        key={key}
                        className={`rounded-lg border p-3 ${key === question.correct_option ? 'bg-green-100' : ''}`}
                    >
                        <span className="font-semibold">
                            {key}
                            {key === question.correct_option && ' · Đáp án đúng'}
                        </span>
                        <Content text={content} />
                    </li>
                ))}
            </ul>
            {question.explanation && <Content text={question.explanation} />}
        </article>
    );
}
