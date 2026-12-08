import { useState } from "react";

export default function Quantity() {
  const [qty, setQty] = useState(1);

  return (
    <div className="flex items-center gap-2">
      <button
        className="rounded bg-slate-200 px-3 py-1.5"
        disabled={qty <= 1}
        onClick={() => setQty((q) => q - 1)}
      >
        -
      </button>
      <span className="w-8 text-center">{qty}</span>
      <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={() => setQty((q) => q + 1)}>
        +
      </button>
    </div>
  );
}
