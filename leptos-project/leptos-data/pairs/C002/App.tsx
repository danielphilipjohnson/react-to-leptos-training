import { useState } from "react";

export default function Toggle() {
  const [show, setShow] = useState(true);

  return (
    <div>
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setShow((s) => !s)}
      >
        {show ? "Hide" : "Show"}
      </button>
      {show && <p className="mt-2 text-slate-700">Now you see me</p>}
    </div>
  );
}
