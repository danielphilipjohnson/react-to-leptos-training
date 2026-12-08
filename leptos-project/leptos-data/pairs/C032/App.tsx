import { useState } from "react";

export default function CopyButton() {
  const [copied, setCopied] = useState(false);

  return (
    <button
      className="rounded bg-slate-900 px-3 py-1.5 text-white"
      onClick={() => setCopied(true)}
    >
      {copied ? "Copied!" : "Copy"}
    </button>
  );
}
