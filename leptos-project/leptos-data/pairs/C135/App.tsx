import { useState } from "react";

export default function ComplexValidator() {
  const [username, setUsername] = useState("");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [touched, setTouched] = useState<Record<string, boolean>>({});

  const touch = (field: string) => setTouched((t) => ({ ...t, [field]: true }));

  const usernameErr =
    username.length < 3 ? "Min 3 characters" :
    !/^[a-zA-Z0-9]+$/.test(username) ? "Alphanumeric only" : "";
  const emailErr =
    !email.includes("@") || !email.includes(".") ? "Invalid email" : "";
  const passwordErr =
    password.length < 8 ? "Min 8 characters" :
    !/\d/.test(password) ? "Needs a number" : "";
  const confirmErr = confirm !== password ? "Passwords don't match" : "";

  const allValid = !usernameErr && !emailErr && !passwordErr && !confirmErr &&
    username && email && password && confirm;

  const fieldClass = (hasErr: boolean, isTouched: boolean) =>
    isTouched && hasErr
      ? "block rounded border border-red-500 px-3 py-1.5"
      : "block rounded border border-slate-300 px-3 py-1.5";

  return (
    <div>
      <input
        className={fieldClass(!!usernameErr, !!touched.username)}
        placeholder="Username"
        value={username}
        onChange={(e) => setUsername(e.target.value)}
        onBlur={() => touch("username")}
      />
      {touched.username && usernameErr && (
        <p className="mt-1 text-sm text-red-600">{usernameErr}</p>
      )}

      <input
        type="email"
        className={`mt-2 ${fieldClass(!!emailErr, !!touched.email)}`}
        placeholder="Email"
        value={email}
        onChange={(e) => setEmail(e.target.value)}
        onBlur={() => touch("email")}
      />
      {touched.email && emailErr && (
        <p className="mt-1 text-sm text-red-600">{emailErr}</p>
      )}

      <input
        type="password"
        className={`mt-2 ${fieldClass(!!passwordErr, !!touched.password)}`}
        placeholder="Password"
        value={password}
        onChange={(e) => setPassword(e.target.value)}
        onBlur={() => touch("password")}
      />
      {touched.password && passwordErr && (
        <p className="mt-1 text-sm text-red-600">{passwordErr}</p>
      )}

      <input
        type="password"
        className={`mt-2 ${fieldClass(!!confirmErr, !!touched.confirm)}`}
        placeholder="Confirm password"
        value={confirm}
        onChange={(e) => setConfirm(e.target.value)}
        onBlur={() => touch("confirm")}
      />
      {touched.confirm && confirmErr && (
        <p className="mt-1 text-sm text-red-600">{confirmErr}</p>
      )}

      <button
        className="mt-3 rounded bg-slate-900 px-3 py-1.5 text-white"
        disabled={!allValid}
      >
        Register
      </button>
    </div>
  );
}
