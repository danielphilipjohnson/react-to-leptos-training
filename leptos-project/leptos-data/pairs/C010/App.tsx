import { useState } from "react";

export default function ThemeToggle() {
  const [dark, setDark] = useState(false);

  return (
    <div className={dark ? "bg-slate-900 p-4 text-white" : "bg-white p-4 text-slate-900"}>
      <button
        className="rounded border border-current px-3 py-1.5"
        onClick={() => setDark((d) => !d)}
      >
        Switch to {dark ? "light" : "dark"}
      </button>
    </div>
  );
}
