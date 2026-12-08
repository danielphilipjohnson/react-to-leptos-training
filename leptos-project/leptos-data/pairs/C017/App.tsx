import { useState } from "react";

export default function LoginGate() {
  const [loggedIn, setLoggedIn] = useState(false);

  return (
    <div>
      {loggedIn ? (
        <p className="text-slate-700">Welcome back!</p>
      ) : (
        <p className="text-slate-500">Please log in</p>
      )}
      <button
        className="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setLoggedIn((l) => !l)}
      >
        {loggedIn ? "Log out" : "Log in"}
      </button>
    </div>
  );
}
