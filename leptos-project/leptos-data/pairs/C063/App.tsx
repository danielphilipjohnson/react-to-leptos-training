import { useState } from "react";

const faces = ["😞", "😐", "🙂", "😄", "🤩"];

export default function FaceRating() {
  const [rating, setRating] = useState(2);

  return (
    <div className="flex gap-2">
      {faces.map((f, i) => (
        <button
          key={f}
          className={i === rating ? "text-3xl ring-2 ring-slate-900 rounded" : "text-3xl opacity-50"}
          onClick={() => setRating(i)}
        >
          {f}
        </button>
      ))}
    </div>
  );
}
