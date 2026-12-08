import { useState } from "react";

export default function PriceFormat() {
  const [cents, setCents] = useState("1299");

  const dollars = (parseFloat(cents || "0") / 100).toFixed(2);

  return (
    <div className="flex items-center gap-2">
      <input
        type="number"
        className="w-24 rounded border border-slate-300 px-3 py-1.5"
        placeholder="cents"
        value={cents}
        onChange={(e) => setCents(e.target.value)}
      />
      <span className="font-semibold text-slate-900">${dollars}</span>
    </div>
  );
}
