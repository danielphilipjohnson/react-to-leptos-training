import { useState } from "react";

export default function CollapsibleSidebar() {
  const [open, setOpen] = useState(true);

  return (
    <div className="flex">
      <aside className={open ? "w-40 bg-slate-100 p-3" : "w-0 overflow-hidden"}>
        <p className="text-slate-700">Nav</p>
      </aside>
      <button className="m-2 rounded bg-slate-900 px-3 py-1.5 text-white" onClick={() => setOpen((o) => !o)}>
        {open ? "Collapse" : "Expand"}
      </button>
    </div>
  );
}
