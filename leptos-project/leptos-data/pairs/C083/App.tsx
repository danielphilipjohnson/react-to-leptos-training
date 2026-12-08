import { createContext, useContext, useState } from "react";

const LangContext = createContext("en");

function Label() {
  const lang = useContext(LangContext);
  return <p className="text-slate-700">{lang === "en" ? "Hello" : "Bonjour"}</p>;
}

export default function LangSwitcher() {
  const [lang, setLang] = useState("en");

  return (
    <LangContext.Provider value={lang}>
      <div>
        <Label />
        <button className="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white" onClick={() => setLang((l) => (l === "en" ? "fr" : "en"))}>
          Toggle language
        </button>
      </div>
    </LangContext.Provider>
  );
}
