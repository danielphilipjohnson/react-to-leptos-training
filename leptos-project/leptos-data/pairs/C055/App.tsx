import { useState } from "react";

export default function DismissableAlert() {
  const [show, setShow] = useState(true);

  return (
    <div>
      {show && (
        <div className="flex items-center justify-between rounded bg-amber-100 px-4 py-2 text-amber-900">
          <span>Update available</span>
          <button className="font-bold" onClick={() => setShow(false)}>
            x
          </button>
        </div>
      )}
      {!show && (
        <button className="rounded bg-slate-200 px-3 py-1.5" onClick={() => setShow(true)}>
          Show again
        </button>
      )}
    </div>
  );
}
