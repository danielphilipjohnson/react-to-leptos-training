import { useState } from "react";

export default function Toast() {
  const [visible, setVisible] = useState(false);

  return (
    <div>
      <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={() => setVisible(true)}>
        Save
      </button>
      {visible && (
        <div className="mt-2 rounded bg-slate-900 px-4 py-2 text-white">Saved successfully</div>
      )}
    </div>
  );
}
