import { useState } from "react";

export default function CopyEmail() {
  const [copied, setCopied] = useState(false);

  return (
    <div className="flex items-center gap-2">
      <span className="text-slate-700">hi@example.com</span>
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setCopied(true)}
      >
        {copied ? "Copied" : "Copy"}
      </button>
    </div>
  );
}
