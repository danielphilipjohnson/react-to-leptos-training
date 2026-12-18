import { useState } from "react";

export default function StarRatingInput() {
  const [rating, setRating] = useState(0);
  const [hovered, setHovered] = useState(0);

  const display = hovered || rating;
  const label =
    rating === 0 ? "No rating" : `${rating} star${rating === 1 ? "" : "s"}`;

  return (
    <div>
      <div className="flex items-center gap-1">
        {[1, 2, 3, 4, 5].map((n) => (
          <button
            key={n}
            className="text-2xl"
            onClick={() => setRating(n)}
            onMouseEnter={() => setHovered(n)}
            onMouseLeave={() => setHovered(0)}
          >
            {n <= display ? "★" : "☆"}
          </button>
        ))}
        <span className="ml-2 text-slate-700">{label}</span>
      </div>
      {rating > 0 && (
        <button
          className="mt-2 rounded bg-slate-200 px-3 py-1.5 text-sm"
          onClick={() => setRating(0)}
        >
          Clear
        </button>
      )}
    </div>
  );
}
