import { useState } from "react";

export default function SplitPanel() {
  const [text, setText] = useState("Hello, Leptos!");

  return (
    <div className="flex gap-4">
      <div className="flex-1 rounded border border-slate-300 p-3">
        <h3 className="text-sm font-semibold text-slate-500">Preview</h3>
        <p className="mt-2 text-slate-700">{text}</p>
        <p className="mt-1 text-sm text-slate-400">{text.length} characters</p>
      </div>
      <div className="flex-1">
        <h3 className="text-sm font-semibold text-slate-500">Editor</h3>
        <textarea
          className="mt-2 w-full rounded border border-slate-300 p-2"
          rows={4}
          value={text}
          onChange={(e) => setText(e.target.value)}
        />
      </div>
    </div>
  );
}
