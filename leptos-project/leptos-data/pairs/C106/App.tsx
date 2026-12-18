import { useState } from "react";

export default function SignupFlow() {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [submitted, setSubmitted] = useState(false);

  const emailOk = email.includes("@") && email.includes(".");
  const passwordsMatch = password === confirm && password.length > 0;
  const showMismatch = confirm.length > 0 && password !== confirm;
  const canSubmit = emailOk && passwordsMatch;

  if (submitted) {
    return <p className="text-green-600">Account created for {email}!</p>;
  }

  return (
    <div>
      <input
        type="email"
        className="block rounded border border-slate-300 px-3 py-1.5"
        placeholder="Email"
        value={email}
        onChange={(e) => setEmail(e.target.value)}
      />
      <input
        type="password"
        className="mt-2 block rounded border border-slate-300 px-3 py-1.5"
        placeholder="Password"
        value={password}
        onChange={(e) => setPassword(e.target.value)}
      />
      <input
        type="password"
        className="mt-2 block rounded border border-slate-300 px-3 py-1.5"
        placeholder="Confirm password"
        value={confirm}
        onChange={(e) => setConfirm(e.target.value)}
      />
      {showMismatch && (
        <p className="mt-1 text-red-600">Passwords do not match</p>
      )}
      <button
        className="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
        disabled={!canSubmit}
        onClick={() => setSubmitted(true)}
      >
        Sign up
      </button>
    </div>
  );
}
