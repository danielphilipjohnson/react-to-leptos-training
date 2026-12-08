import { useState } from "react";

export default function PasswordToggle() {
  const [visible, setVisible] = useState(false);

  return (
    <div className="flex items-center gap-2">
      <input
        type={visible ? "text" : "password"}
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Password"
      />
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setVisible((v) => !v)}
      >
        {visible ? "Hide" : "Show"}
      </button>
    </div>
  );
}
