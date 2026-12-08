import { useState } from "react";

export default function Calc() {
  const [a, setA] = useState("2");
  const [b, setB] = useState("3");
  const [op, setOp] = useState("+");

  const x = parseFloat(a || "0");
  const y = parseFloat(b || "0");
  const result = op === "+" ? x + y : op === "-" ? x - y : op === "*" ? x * y : y !== 0 ? x / y : NaN;

  return (
    <div className="flex items-center gap-2">
      <input type="number" className="w-20 rounded border border-slate-300 px-2 py-1.5" value={a} onChange={(e) => setA(e.target.value)} />
      <select className="rounded border border-slate-300 px-2 py-1.5" value={op} onChange={(e) => setOp(e.target.value)}>
        <option value="+">+</option>
        <option value="-">-</option>
        <option value="*">*</option>
        <option value="/">/</option>
      </select>
      <input type="number" className="w-20 rounded border border-slate-300 px-2 py-1.5" value={b} onChange={(e) => setB(e.target.value)} />
      <span className="font-semibold text-slate-900">= {result}</span>
    </div>
  );
}
