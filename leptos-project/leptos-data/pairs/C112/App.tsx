import { useState } from "react";

export default function OnboardingWizard() {
  const [step, setStep] = useState(0);
  const [done, setDone] = useState(false);

  const steps = ["Welcome", "Features", "Get Started"];
  const total = steps.length;

  if (done) {
    return (
      <div>
        <h1 className="text-xl font-bold text-slate-900">Welcome aboard!</h1>
        <p className="mt-2 text-slate-700">Your account is ready to go.</p>
      </div>
    );
  }

  return (
    <div>
      <div className="mb-2 h-2 w-full rounded bg-slate-200">
        <div
          className="h-2 rounded bg-slate-900 transition-all"
          style={{ width: `${((step + 1) / total) * 100}%` }}
        />
      </div>
      <p className="text-sm text-slate-500">
        Step {step + 1} of {total}
      </p>

      <div className="mt-4">
        {step === 0 && (
          <div>
            <h2 className="text-lg font-semibold text-slate-700">Welcome</h2>
            <p className="text-slate-700">Thanks for joining us!</p>
          </div>
        )}
        {step === 1 && (
          <div>
            <h2 className="text-lg font-semibold text-slate-700">Features</h2>
            <p className="text-slate-700">Here is what you can do.</p>
          </div>
        )}
        {step === 2 && (
          <div>
            <h2 className="text-lg font-semibold text-slate-700">Get Started</h2>
            <p className="text-slate-700">You are all set.</p>
          </div>
        )}
      </div>

      <div className="mt-4 flex items-center gap-2">
        {step > 0 && (
          <button
            className="rounded bg-slate-200 px-3 py-1.5"
            onClick={() => setStep((s) => s - 1)}
          >
            Back
          </button>
        )}
        {step < total - 1 ? (
          <button
            className="rounded bg-slate-900 px-3 py-1.5 text-white"
            onClick={() => setStep((s) => s + 1)}
          >
            Next
          </button>
        ) : (
          <button
            className="rounded bg-slate-900 px-3 py-1.5 text-white"
            onClick={() => setDone(true)}
          >
            Finish
          </button>
        )}
        <button
          className="ml-auto text-sm text-slate-500 underline"
          onClick={() => setDone(true)}
        >
          Skip
        </button>
      </div>
    </div>
  );
}
