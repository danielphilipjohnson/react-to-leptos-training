import { useState } from "react";

const tabs = ["Profile", "Settings", "Billing"];

export default function Tabs() {
  const [active, setActive] = useState(0);

  return (
    <div>
      <div className="flex gap-2 border-b border-slate-200">
        {tabs.map((t, i) => (
          <button
            key={t}
            className={i === active ? "border-b-2 border-slate-900 px-3 py-1.5 font-medium" : "px-3 py-1.5 text-slate-500"}
            onClick={() => setActive(i)}
          >
            {t}
          </button>
        ))}
      </div>
      {active === 0 && <p className="mt-2 text-slate-700">Profile panel</p>}
      {active === 1 && <p className="mt-2 text-slate-700">Settings panel</p>}
      {active === 2 && <p className="mt-2 text-slate-700">Billing panel</p>}
    </div>
  );
}
