import { useState } from "react";

export default function DropdownMenu() {
  const [open, setOpen] = useState(false);

  return (
    <div className="relative">
      <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={() => setOpen((o) => !o)}>
        Menu
      </button>
      {open && (
        <div className="absolute mt-1 w-40 rounded border border-slate-200 bg-white py-1 shadow-lg">
          <button className="block w-full px-4 py-1.5 text-left text-slate-700 hover:bg-slate-100" onClick={() => setOpen(false)}>
            Profile
          </button>
          <button className="block w-full px-4 py-1.5 text-left text-slate-700 hover:bg-slate-100" onClick={() => setOpen(false)}>
            Logout
          </button>
        </div>
      )}
    </div>
  );
}
