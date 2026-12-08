import { useState } from "react";

export default function Modal() {
  const [open, setOpen] = useState(false);

  return (
    <div>
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setOpen(true)}
      >
        Open modal
      </button>
      {open && (
        <div className="fixed inset-0 flex items-center justify-center bg-black/50">
          <div className="rounded bg-white p-6 shadow-lg">
            <p className="text-slate-900">Hello from the modal</p>
            <button
              className="mt-3 rounded bg-slate-200 px-3 py-1.5"
              onClick={() => setOpen(false)}
            >
              Close
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
