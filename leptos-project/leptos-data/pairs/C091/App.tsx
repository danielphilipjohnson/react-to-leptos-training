import { useState } from "react";

export default function ConfirmDialog() {
  const [confirming, setConfirming] = useState(false);
  const [deleted, setDeleted] = useState(false);

  return (
    <div>
      {deleted ? (
        <p className="text-slate-500">Item deleted</p>
      ) : (
        <button className="rounded bg-red-600 px-3 py-1.5 text-white" onClick={() => setConfirming(true)}>
          Delete
        </button>
      )}
      {confirming && !deleted && (
        <div className="mt-2 flex gap-2">
          <button
            className="rounded bg-red-600 px-3 py-1.5 text-white"
            onClick={() => {
              setDeleted(true);
              setConfirming(false);
            }}
          >
            Confirm
          </button>
          <button className="rounded bg-slate-200 px-3 py-1.5" onClick={() => setConfirming(false)}>
            Cancel
          </button>
        </div>
      )}
    </div>
  );
}
