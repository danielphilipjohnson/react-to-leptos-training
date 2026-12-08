import { useState } from "react";

export default function TempConverter() {
  const [celsius, setCelsius] = useState("0");

  const fahrenheit = Math.round((parseFloat(celsius || "0") * 9) / 5 + 32);

  return (
    <div className="flex items-center gap-2">
      <input
        type="number"
        className="w-24 rounded border border-slate-300 px-3 py-1.5"
        value={celsius}
        onChange={(e) => setCelsius(e.target.value)}
      />
      <span className="text-slate-700">°C =</span>
      <span className="font-semibold text-slate-900">{fahrenheit}°F</span>
    </div>
  );
}
