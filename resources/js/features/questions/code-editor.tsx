import { EditorState } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import { basicSetup } from 'codemirror';
import { useEffect, useRef } from 'react';

interface Props {
    initial: string;
    onChange: (text: string) => void;
    onReady: (jump: (line: number) => void) => void;
}

export default function CodeEditor({ initial, onChange, onReady }: Props) {
    const host = useRef<HTMLDivElement>(null);
    useEffect(() => {
        if (!host.current) return;
        const view = new EditorView({
            parent: host.current,
            state: EditorState.create({
                doc: initial,
                extensions: [
                    basicSetup,
                    EditorView.lineWrapping,
                    EditorView.contentAttributes.of({ 'aria-label': 'Nội dung TXT' }),
                    EditorView.updateListener.of((update) => {
                        if (update.docChanged) onChange(update.state.doc.toString());
                    }),
                ],
            }),
        });
        onReady((line) => {
            const at = view.state.doc.line(Math.min(view.state.doc.lines, Math.max(1, line))).from;
            view.dispatch({ selection: { anchor: at }, scrollIntoView: true });
            view.focus();
        });
        return () => view.destroy();
    }, [initial, onChange, onReady]);

    return <div ref={host} className="min-w-0 rounded-lg border-2 bg-white [&_.cm-editor]:min-h-64" />;
}
