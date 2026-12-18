import { useState } from "react";

export default function WizardStepper() {
  const [step, setStep] = useState(0);
  const [email, setEmail] = useState("");
  const [name, setName] = useState("");
  const [bio, setBio] = useState("");
  const [submitted, setSubmitted] = useState(false);

  const emailOk = email.includes("@") && email.includes(".");
  const nameOk = name.trim().length >= 2;

  const steps = ["Account", "Profile", "Review"];

  if (submitted) {
    return <p className="text-green-600">Submitted!</p>;
  }

  return (
    <div>
      <div className="mb-4 flex gap-2">
        {steps.map((s, i) => (
          <span
            key={s}
            className={
              i === step
                ? "rounded bg-slate-900 px-3 py-1 text-white"
                : "rounded bg-slate-200 px-3 py-1 text-slate-700"
            }
          >
            {s}
          </span>
        ))}
      </div>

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
          <textarea
            className="ml-2 rounded border border-slate-300 p-2"
            placeholder="Bio"
            value={bio}
            onChange={(e) => setBio(e.target.value)}
          />
          <div className="mt-2">
            <button
              className="rounded bg-slate-200 px-3 py-1.5"
              onClick={() => setStep(0)}
            >
              Back
            </button>
            <button
              className="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
              disabled={!nameOk}
              onClick={() => setStep(2)}
            >
              Next
            </button>
          </div>
        </div>
      )}

      {step === 2 && (
        <div>
          <p className="text-slate-700">Email: {email}</p>
          <p className="text-slate-700">Name: {name}</p>
          <p className="text-slate-700">Bio: {bio}</p>
          <div className="mt-2">
            <button
              className="rounded bg-slate-200 px-3 py-1.5"
              onClick={() => setStep(1)}
            >
              Back
            </button>
            <button
              className="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
              onClick={() => setSubmitted(true)}
            >
              Submit
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
