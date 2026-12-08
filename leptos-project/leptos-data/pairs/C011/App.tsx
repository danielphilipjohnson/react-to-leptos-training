import { useState } from "react";

export default function SelectColor() {
  const [color, setColor] = useState("red");

  return (
    <div>
      <select
        className="rounded border border-slate-300 px-3 py-1.5"
        value={color}
        onChange={(e) => setColor(e.target.value)}
      >
        <option value="red">Red</option>
        <option value="green">Green</option>
        <option value="blue">Blue</option>
      </select>
      <p className="mt-2 text-slate-700">Selected: {color}</p>
    </div>
  );
}
