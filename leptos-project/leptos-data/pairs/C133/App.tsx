import { useEffect, useRef, useState } from "react";

export default function ContextMenu() {
  const [open, setOpen] = useState(false);
  const [toast, setToast] = useState("");
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const handleClick = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    document.addEventListener("mousedown", handleClick);
    return () => document.removeEventListener("mousedown", handleClick);
  }, [open]);

  const action = (name: string) => {
    setToast(`Action: ${name}`);
    setOpen(false);
    setTimeout(() => setToast(""), 2000);
  };

  return (
    <div ref={ref} className="relative inline-block">
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setOpen((o) => !o)}
      >
        Actions
      </button>
      {open && (
        <div className="absolute left-0 top-full mt-1 w-36 rounded border border-slate-300 bg-white shadow-lg">
          {["Edit", "Duplicate", "Delete"].map((item) => (
            <button
              key={item}
              className="block w-full px-3 py-2 text-left text-sm text-slate-700 hover:bg-slate-100"
              onClick={() => action(item)}
            >
              {item}
            </button>
          ))}
        </div>
      )}
      {toast && (
        <p className="mt-2 rounded bg-slate-800 px-3 py-1.5 text-sm text-white">
          {toast}
        </p>
      )}
    </div>
  );
}
