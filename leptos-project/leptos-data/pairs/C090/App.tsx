import { useState } from "react";

export default function CustomStepper({ step }: { step: number }) {
  const [value, setValue] = useState(0);

  return (
    <div className="flex items-center gap-2">
      <button className="rounded bg-slate-200 px-3 py-1.5" onClick={() => setValue((v) => v - step)}>
        -{step}
      </button>
      <span className="w-8 text-center">{value}</span>
      <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={() => setValue((v) => v + step)}>
        +{step}
      </button>
    </div>
  );
}
