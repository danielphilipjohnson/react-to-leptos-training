import { useState } from "react";

export default function FormWithSelect() {
  const [name, setName] = useState("");
  const [country, setCountry] = useState("");
  const [plan, setPlan] = useState("");
  const [submitted, setSubmitted] = useState(false);

  const valid = name.trim() !== "" && country !== "" && plan !== "";

  const reset = () => {
    setName("");
    setCountry("");
    setPlan("");
    setSubmitted(false);
  };

  if (submitted) {
    return (
      <div>
        <p className="text-green-600">
          {name} from {country} on {plan} plan
        </p>
        <button className="mt-2 rounded bg-slate-200 px-3 py-1.5" onClick={reset}>
          Reset
        </button>
      </div>
    );
  }

  return (
    <div>
      <input
        className="block rounded border border-slate-300 px-3 py-1.5"
        placeholder="Name"
        value={name}
        onChange={(e) => setName(e.target.value)}
      />
      <select
        className="mt-2 block rounded border border-slate-300 px-3 py-1.5"
        value={country}
        onChange={(e) => setCountry(e.target.value)}
      >
        <option value="">Select country...</option>
        <option value="US">US</option>
        <option value="UK">UK</option>
        <option value="DE">DE</option>
        <option value="FR">FR</option>
        <option value="JP">JP</option>
      </select>
      <div className="mt-2 flex gap-3">
        {["Free", "Pro", "Team"].map((p) => (
          <label key={p} className="flex items-center gap-1 text-slate-700">
            <input
              type="radio"
              name="plan"
              value={p}
              checked={plan === p}
              onChange={() => setPlan(p)}
            />
            {p}
          </label>
        ))}
      </div>
      <button
        className="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
        disabled={!valid}
        onClick={() => setSubmitted(true)}
      >
        Submit
      </button>
    </div>
  );
}
