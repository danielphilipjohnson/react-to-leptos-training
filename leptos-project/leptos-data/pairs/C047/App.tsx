import { useState } from "react";

export default function StepForm() {
  const [step, setStep] = useState(0);
  const [name, setName] = useState("");

  return (
    <div>
      {step === 0 && (
        <div>
          <input
            className="rounded border border-slate-300 px-3 py-1.5"
            placeholder="Name"
            value={name}
            onChange={(e) => setName(e.target.value)}
          />
          <button
            className="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
            disabled={!name}
            onClick={() => setStep(1)}
          >
            Next
          </button>
        </div>
      )}
      {step === 1 && (
        <div>
          <p className="text-slate-700">Hello, {name}!</p>
          <button className="mt-2 rounded bg-slate-200 px-3 py-1.5" onClick={() => setStep(0)}>
            Back
          </button>
        </div>
      )}
    </div>
  );
}
