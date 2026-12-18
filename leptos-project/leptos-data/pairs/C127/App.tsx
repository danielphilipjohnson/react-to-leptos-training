import { createContext, useContext, useState } from "react";

const ThemeContext = createContext<{
  dark: boolean;
  toggle: () => void;
}>({ dark: false, toggle: () => {} });

function ThemeToggleButton() {
  const { dark, toggle } = useContext(ThemeContext);
  return (
    <button
      className="rounded bg-slate-900 px-3 py-1.5 text-white"
      onClick={toggle}
    >
      {dark ? "Switch to Light" : "Switch to Dark"}
    </button>
  );
}

function ThemePanel() {
  const { dark } = useContext(ThemeContext);
  return (
    <div
      className={
        dark
          ? "mt-2 rounded bg-slate-900 p-4 text-white"
          : "mt-2 rounded bg-slate-100 p-4 text-slate-900"
      }
    >
      {dark ? "Dark mode active" : "Light mode active"}
    </div>
  );
}

export default function ThemeContext() {
  const [dark, setDark] = useState(false);
  const toggle = () => setDark((d) => !d);

  return (
    <ThemeContext.Provider value={{ dark, toggle }}>
      <div>
        <ThemeToggleButton />
        <ThemePanel />
      </div>
    </ThemeContext.Provider>
  );
}
