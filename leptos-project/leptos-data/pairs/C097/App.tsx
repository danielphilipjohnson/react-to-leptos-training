import { useEffect, useState } from "react";

export default function ThemePersist() {
  const [dark, setDark] = useState(() => localStorage.getItem("theme") === "dark");

  useEffect(() => {
    localStorage.setItem("theme", dark ? "dark" : "light");
  }, [dark]);

  return (
    <button
      className={dark ? "rounded bg-slate-900 px-3 py-1.5 text-white" : "rounded bg-slate-200 px-3 py-1.5 text-slate-900"}
      onClick={() => setDark((d) => !d)}
    >
      {dark ? "Dark" : "Light"}
    </button>
  );
}
