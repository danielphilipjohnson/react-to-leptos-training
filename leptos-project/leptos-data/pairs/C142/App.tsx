import { useState } from "react";

export default function ChatUI() {
  const [messages, setMessages] = useState<string[]>([]);
  const [input, setInput] = useState("");

  const send = () => {
    const text = input.trim();
    if (!text) return;
    setMessages((m) => [...m, `[${m.length + 1}] ${text}`]);
    setInput("");
  };

  return (
    <div>
      <div className="h-48 overflow-y-auto rounded border border-slate-300 p-2">
        {messages.length === 0 ? (
          <p className="text-slate-400">No messages yet</p>
        ) : (
          messages.map((m, i) => (
            <p key={i} className="text-slate-700">
              {m}
            </p>
          ))
        )}
      </div>
      <div className="mt-2 flex gap-2">
        <input
          className="flex-1 rounded border border-slate-300 px-3 py-1.5"
          placeholder="Type a message..."
          value={input}
          onChange={(e) => setInput(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && send()}
        />
        <button
          className="rounded bg-slate-900 px-3 py-1.5 text-white"
          onClick={send}
        >
          Send
        </button>
        <button
          className="rounded bg-slate-200 px-3 py-1.5"
          onClick={() => setMessages([])}
        >
          Clear
        </button>
      </div>
    </div>
  );
}
