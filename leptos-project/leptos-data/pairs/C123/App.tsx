import { useState } from "react";

const UNIT_PRICE = 9.99;

export default function QuantitySelector() {
  const [qty, setQty] = useState(1);

  const clamp = (v: number) => Math.min(10, Math.max(1, v));
  const total = (qty * UNIT_PRICE).toFixed(2);

  return (
    <div>
      <div className="flex items-center gap-2">
        <button
          className="rounded bg-slate-200 px-3 py-1.5"
          disabled={qty <= 1}
          onClick={() => setQty((q) => clamp(q - 1))}
        >
          −
        </button>
        <span className="w-8 text-center font-mono">{qty}</span>
        <button
          className="rounded bg-slate-900 px-3 py-1.5 text-white"
          disabled={qty >= 10}
          onClick={() => setQty((q) => clamp(q + 1))}
        >
          +
        </button>
      </div>
      <div className="mt-2 flex gap-2">
        {[1, 5, 10].map((preset) => (
          <button
            key={preset}
            className="rounded border border-slate-300 px-3 py-1 text-sm text-slate-700"
            onClick={() => setQty(preset)}
          >
            {preset}
          </button>
        ))}
      </div>
      <p className="mt-2 text-slate-700">
        Total: <span className="font-bold">${total}</span>
      </p>
      {qty >= 10 && <p className="mt-1 text-sm text-red-600">Max reached</p>}
    </div>
  );
}
