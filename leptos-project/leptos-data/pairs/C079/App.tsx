import { useState } from "react";

export default function ChatBubbles() {
  const [msgs, setMsgs] = useState<string[]>(["Hello"]);
  const [text, setText] = useState("");

  const send = () => {
    const t = text.trim();
    if (!t) return;
    setMsgs((m) => [...m, t]);
    setText("");
  };

  return (
    <div>
      <div className="flex flex-col gap-1">
        {msgs.map((m, i) => (
          <span key={i} className="w-fit rounded bg-slate-200 px-3 py-1 text-sm text-slate-800">
            {m}
          </span>
        ))}
      </div>
      <div className="mt-2 flex gap-2">
        <input className="rounded border border-slate-300 px-3 py-1.5" value={text} onChange={(e) => setText(e.target.value)} />
        <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={send}>
          Send
        </button>
      </div>
    </div>
  );
}
