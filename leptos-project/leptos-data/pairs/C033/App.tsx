import { useState } from "react";

const long = "Leptos is a fine-grained reactive framework for Rust. It compiles to WebAssembly and updates the DOM surgically, so components stay fast even as apps grow.";

export default function ReadMore() {
  const [expanded, setExpanded] = useState(false);

  return (
    <div className="max-w-md">
      <p className="text-slate-700">{expanded ? long : long.slice(0, 60) + "..."}</p>
      <button
        className="mt-1 text-sm font-medium text-slate-900 underline"
        onClick={() => setExpanded((e) => !e)}
      >
        {expanded ? "Read less" : "Read more"}
      </button>
    </div>
  );
}
