import { useState } from "react";

const products = [
  { name: "Cheap", price: 5 },
  { name: "Mid", price: 20 },
  { name: "Expensive", price: 100 },
];

export default function PriceRangeFilter() {
  const [max, setMax] = useState(50);

  const visible = products.filter((p) => p.price <= max);

  return (
    <div>
      <input type="range" min={0} max={100} className="w-40" value={max} onChange={(e) => setMax(Number(e.target.value))} />
      <p className="mt-1 text-sm text-slate-500">max ${max}</p>
      <ul className="mt-1 list-disc pl-5 text-slate-700">
        {visible.map((p) => (
          <li key={p.name}>
            {p.name} (${p.price})
          </li>
        ))}
      </ul>
    </div>
  );
}
