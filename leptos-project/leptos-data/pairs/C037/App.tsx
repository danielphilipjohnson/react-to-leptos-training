import { useState } from "react";

const links = ["Home", "About", "Contact"];

export default function NavBar() {
  const [active, setActive] = useState("Home");

  return (
    <nav className="flex gap-4 border-b border-slate-200 pb-2">
      {links.map((l) => (
        <button
          key={l}
          className={l === active ? "font-semibold text-slate-900 underline" : "text-slate-500"}
          onClick={() => setActive(l)}
        >
          {l}
        </button>
      ))}
    </nav>
  );
}
