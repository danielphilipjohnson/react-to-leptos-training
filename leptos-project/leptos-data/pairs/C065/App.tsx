import { useState } from "react";

export default function StepDots() {
  const [step, setStep] = useState(0);
  const total = 4;

  return (
    <div>
      <div className="flex gap-2">
        {Array.from({ length: total }, (_, i) => (
          <span
            key={i}
            className={i <= step ? "h-3 w-3 rounded-full bg-slate-900" : "h-3 w-3 rounded-full bg-slate-300"}
          />
        ))}
      </div>
      <button
        className="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
        disabled={step >= total - 1}
        onClick={() => setStep((s) => s + 1)}
      >
        Next step
      </button>
    </div>
  );
}
