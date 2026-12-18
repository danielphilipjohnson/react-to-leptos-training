import { createContext, useContext, useState, ReactNode } from "react";

const TabsContext = createContext<{
  active: number;
  setActive: (i: number) => void;
}>({ active: 0, setActive: () => {} });

function Tabs({ children }: { children: ReactNode }) {
  const [active, setActive] = useState(0);
  return (
    <TabsContext.Provider value={{ active, setActive }}>
      <div>{children}</div>
    </TabsContext.Provider>
  );
}

function Tab({ index, label }: { index: number; label: string }) {
  const { active, setActive } = useContext(TabsContext);
  return (
    <button
      className={
        active === index
          ? "border-b-2 border-slate-900 px-3 py-2 font-semibold"
          : "px-3 py-2 text-slate-500"
      }
      onClick={() => setActive(index)}
    >
      {label}
    </button>
  );
}

function Panel({ index, children }: { index: number; children: ReactNode }) {
  const { active } = useContext(TabsContext);
  return active === index ? (
    <div className="mt-2 text-slate-700">{children}</div>
  ) : null;
}

export default function CompoundTabs() {
  return (
    <Tabs>
      <div className="flex gap-2 border-b border-slate-300">
        <Tab index={0} label="One" />
        <Tab index={1} label="Two" />
        <Tab index={2} label="Three" />
      </div>
      <Panel index={0}>First panel</Panel>
      <Panel index={1}>Second panel</Panel>
      <Panel index={2}>Third panel</Panel>
    </Tabs>
  );
}
