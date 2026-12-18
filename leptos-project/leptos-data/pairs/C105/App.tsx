import { useState } from "react";

export default function MultiStepForm() {
  const [step, setStep] = useState(0);
  const [name, setName] = useState("");
  const [email, setEmail] = useState("");
  const [street, setStreet] = useState("");
  const [city, setCity] = useState("");
  const [submitted, setSubmitted] = useState(false);

  const detailsOk = name.trim() !== "" && email.trim() !== "";
  const addressOk = street.trim() !== "" && city.trim() !== "";

  if (submitted) {
    return <p className="text-green-600">Form submitted!</p>;
  }

  return (
    <div>
      {step === 0 && (
        <div>
          <h2 className="text-lg font-semibold text-slate-700">Details</h2>
          <input
            className="mt-2 block rounded border border-slate-300 px-3 py-1.5"
            placeholder="Name"
            value={name}
            onChange={(e) => setName(e.target.value)}
          />
          <input
            type="email"
            className="mt-2 block rounded border border-slate-300 px-3 py-1.5"
            placeholder="Email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
          />
          <button
            className="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
            disabled={!detailsOk}
            onClick={() => setStep(1)}
          >
            Continue
          </button>
        </div>
      )}

      {step === 1 && (
        <div>
          <h2 className="text-lg font-semibold text-slate-700">Address</h2>
          <input
            className="mt-2 block rounded border border-slate-300 px-3 py-1.5"
            placeholder="Street"
            value={street}
            onChange={(e) => setStreet(e.target.value)}
          />
          <input
            className="mt-2 block rounded border border-slate-300 px-3 py-1.5"
            placeholder="City"
            value={city}
            onChange={(e) => setCity(e.target.value)}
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
              disabled={!addressOk}
              onClick={() => setStep(2)}
            >
              Continue
            </button>
          </div>
        </div>
      )}

      {step === 2 && (
        <div>
          <h2 className="text-lg font-semibold text-slate-700">Confirmation</h2>
          <p className="text-slate-700">Name: {name}</p>
          <p className="text-slate-700">Email: {email}</p>
          <p className="text-slate-700">Street: {street}</p>
          <p className="text-slate-700">City: {city}</p>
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
