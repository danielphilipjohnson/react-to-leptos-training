import { createContext, useContext, useState } from "react";

const ThemeContext = createContext<{ dark: boolean; toggle: () => void }>({
  dark: false,
  toggle: () => {},
});

function ThemedButton() {
  const { dark, toggle } = useContext(ThemeContext);
  return (
    <button className="rounded border border-current px-3 py-1.5" onClick={toggle}>
      {dark ? "Light mode" : "Dark mode"}
    </button>
  );
}

export default function ThemeProvider() {
  const [dark, setDark] = useState(false);

  return (
    <ThemeContext.Provider value={{ dark, toggle: () => setDark((d) => !d) }}>
      <div className={dark ? "bg-slate-900 p-4 text-white" : "bg-white p-4 text-slate-900"}>
        <ThemedButton />
      </div>
    </ThemeContext.Provider>
  );
}
