import { useState } from "react";

export default function Wizard() {
  const [step, setStep] = useState(0);
  const [email, setEmail] = useState("");
  const [name, setName] = useState("");

  const emailOk = email.includes("@") && email.includes(".");
  const nameOk = name.trim().length >= 2;

  return (
    <div>
      {step === 0 && (
        <div>
          <input
            type="email"
            className="rounded border border-slate-300 px-3 py-1.5"
            placeholder="Email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
          />
          <button
            className="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
            disabled={!emailOk}
            onClick={() => setStep(1)}
          >
            Next
          </button>
        </div>
      )}
      {step === 1 && (
        <div>
          <input
            className="rounded border border-slate-300 px-3 py-1.5"
            placeholder="Name"
            value={name}
            onChange={(e) => setName(e.target.value)}
          />
          <button
            className="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
            disabled={!nameOk}
            onClick={() => setStep(2)}
          >
            Next
          </button>
        </div>
      )}
      {step === 2 && (
        <div>
          <p className="text-slate-700">Done: {name} ({email})</p>
          <button className="mt-2 rounded bg-slate-200 px-3 py-1.5" onClick={() => setStep(0)}>
            Restart
          </button>
        </div>
      )}
    </div>
  );
}
