import { useState } from "react";

export default function StarRating() {
  const [rating, setRating] = useState(0);

  return (
    <div className="flex gap-1">
      {[1, 2, 3, 4, 5].map((s) => (
        <button key={s} className="text-2xl" onClick={() => setRating(s)}>
          {rating >= s ? "★" : "☆"}
        </button>
      ))}
    </div>
  );
}
