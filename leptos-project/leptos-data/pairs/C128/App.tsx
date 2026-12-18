import { useState } from "react";

export default function ControlledInput() {
  const [value, setValue] = useState("");
  const [uppercase, setUppercase] = useState(false);

  const display = uppercase ? value.toUpperCase() : value;

  return (
    <div>
      <p className="text-slate-700">Current value: {display || "(empty)"}</p>
      <input
        className="mt-2 block rounded border border-slate-300 px-3 py-1.5"
        placeholder="Type something..."
        value={value}
        maxLength={20}
        onChange={(e) => setValue(e.target.value)}
      />
      <div className="mt-2 flex gap-2">
        <button
          className="rounded bg-slate-200 px-3 py-1.5"
          onClick={() => setValue("")}
        >
          Clear
        </button>
        <button
          className={
            uppercase
              ? "rounded bg-slate-900 px-3 py-1.5 text-white"
              : "rounded bg-slate-200 px-3 py-1.5"
          }
          onClick={() => setUppercase((u) => !u)}
        >
          Uppercase: {uppercase ? "ON" : "OFF"}
        </button>
      </div>
    </div>
  );
}
