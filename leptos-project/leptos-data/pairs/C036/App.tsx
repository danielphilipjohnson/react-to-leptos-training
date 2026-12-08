import { useState } from "react";

const slides = ["Slide 1", "Slide 2", "Slide 3"];

export default function Carousel() {
  const [index, setIndex] = useState(0);

  return (
    <div className="flex items-center gap-3">
      <button className="rounded bg-slate-200 px-3 py-1.5" onClick={() => setIndex((i) => (i - 1 + slides.length) % slides.length)}>
        Prev
      </button>
      <p className="w-24 text-center font-medium text-slate-900">{slides[index]}</p>
      <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={() => setIndex((i) => (i + 1) % slides.length)}>
        Next
      </button>
    </div>
  );
}
