import { useState } from "react";

const colors = ["red", "green", "blue"];

export default function RadioColor() {
  const [color, setColor] = useState("red");

  return (
    <div className="flex items-center gap-4">
      {colors.map((c) => (
        <label key={c} className="flex items-center gap-1 text-slate-700">
          <input
            type="radio"
            name="color"
            value={c}
            checked={color === c}
            onChange={() => setColor(c)}
          />
          {c}
        </label>
      ))}
    </div>
  );
}
